//! N5b2a independent pre-code actual signed-zero G drive, diagnostic and legacy rejection.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    }
}
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-14,
            absolute_v: 1e-14,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 8,
        max_backtracks_per_direction: 4,
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn ph(p: NativeMnaPhysicalReceiptV1, w: [f64; 6]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(w)
    {
        near(a, b);
    }
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
    assert!(
        p.power_balance_w.abs() <= 64. * f64::EPSILON * w[..4].iter().map(|x| x.abs()).sum::<f64>()
    );
}
type DC = NativeMnaDriveCodeV1;
type DO = NativeMnaDriveOperandV1;
fn input(e: NativeMnaDriveErrorV1, o: DO, c: DC, i: Option<u64>, w: Option<u64>) {
    assert_eq!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            operand: o,
            code: c,
            index: i,
            raw_word: w
        }
    );
}
fn unchanged(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1, no_work: bool) {
    assert_eq!(a.live_owners, b.live_owners);
    assert_eq!(a.live_pin_slots, b.live_pin_slots);
    assert_eq!(a.live_reservations, b.live_reservations);
    assert_eq!(a.committed_bytes, b.committed_bytes);
    assert_eq!(a.pending_bytes, b.pending_bytes);
    assert_eq!(a.payload_spent, b.payload_spent);
    if no_work {
        assert_eq!(a.work_spent, b.work_spent);
    }
}
fn raw(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}
#[test]
fn exact_and_allocated_zero_rows_mixed_sparse_program() {
    let l = limits();
    let (ctx, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(
            &[
                1, 0, 2, X, X, 0, 0, 1, X, X, 2, 2, 1, X, X, 4, 0, 1, X, X, 10, 1, 2, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[2., 1., -1., 1., 0., 4.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(2, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0, 2, 4], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2., 4., 6.], &NO).unwrap().0;
    let authored = [-2., 2., -0., 0., 0., -0., 2., -2., 0., 4., -4., 2.];
    let v = j.import_f64(&authored, &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let (pr, r) = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &v, &NO)
        .unwrap();
    let d = pr.descriptor();
    assert_eq!(d, r.descriptor);
    assert_eq!(d.schema_version, 3);
    assert_eq!(d.source, s.receipt().source);
    assert!(!d.source.has_open_conductance);
    assert_eq!(d.source.source_owner_ids, [t.owner_id(), p.owner_id()]);
    assert_eq!(d.structure_owner_ids, s.receipt().owner_ids);
    assert_eq!(
        d.drive_owner_ids,
        [o.owner_id(), tm.owner_id(), v.owner_id()]
    );
    assert_eq!((d.source_count, d.knot_count, d.value_count), (3, 4, 12));
    assert_eq!(r.metadata_work.authorized, 64);
    assert_eq!(r.scan_work.authorized, 16 * 3 + 8 * 4 + 9 * 12);
    unchanged(before, ctx.snapshot().unwrap(), false);
    for k in 0..4 {
        let start = k * 3;
        let b = ctx.snapshot().unwrap();
        let (q, r) = j
            .sample_native_mna_drive_program_v1(&pr, 2. * k as f64, &NO)
            .unwrap();
        assert_eq!(r.descriptor, q.descriptor());
        assert_eq!(r.descriptor.program, d);
        assert_eq!(
            (
                r.descriptor.knot_index,
                r.descriptor.row_start,
                r.descriptor.row_len
            ),
            (k as u64, start as u64, 3)
        );
        assert!(std::ptr::eq(q.values(), &v.as_slice()[start..start + 3]));
        assert_eq!(raw(q.values()), raw(&authored[start..start + 3]));
        unchanged(b, ctx.snapshot().unwrap(), false);
    }
    for (index, time, expect) in [
        (0, 1., [-1., 1., -0.]),
        (1, 3., [1., -1., 0.]),
        (2, 5., [3., -3., 1.]),
    ] {
        let b = ctx.snapshot().unwrap();
        let (q, r) = j
            .sample_native_mna_drive_pwl_v1(&permit, &pr, time, &NO)
            .unwrap();
        let (
            NativeMnaDrivePwlSampleV1::Interpolated(q),
            NativeMnaDrivePwlReceiptV1::Interpolated(r),
        ) = (q, r)
        else {
            panic!("owned interior")
        };
        assert_eq!(q.descriptor(), r.descriptor);
        assert_eq!(r.descriptor.program, d);
        assert_eq!(r.descriptor.target_time_bits, time.to_bits());
        assert_eq!(
            (r.descriptor.lower_knot_index, r.descriptor.upper_knot_index),
            (index, index + 1)
        );
        assert_eq!(r.interpolation_work.authorized, 512 * 3);
        assert_eq!(r.initialized_values, 3);
        assert_eq!(raw(q.values()), raw(&expect));
        assert_eq!(ctx.snapshot().unwrap().live_owners, b.live_owners + 1);
        drop(q);
        unchanged(b, ctx.snapshot().unwrap(), false);
    }
    assert_eq!(raw(pr.values()), raw(&authored));
    assert_eq!(p.as_slice(), [2., 1., -1., 1., 0., 4.]);
    input(
        j.bind_native_mna_drive_program_v1(&s, &o, &tm, &v, &NO)
            .unwrap_err(),
        DO::Ordinals,
        DC::UnsupportedDevice,
        Some(2),
        Some(10),
    );
    input(
        j.bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
            .unwrap_err(),
        DO::Values,
        DC::NonPositiveConductance,
        Some(2),
        Some((-0_f64).to_bits()),
    );
    for invalid in [-1., -f64::from_bits(1)] {
        let mut a = authored;
        a[11] = invalid;
        let vv = j.import_f64(&a, &NO).unwrap().0;
        let e = j
            .bind_native_mna_drive_program_v3(&s, &o, &tm, &vv, &NO)
            .unwrap_err();
        assert_eq!(e.stage, NativeMnaDriveStageV1::Values);
        input(
            e,
            DO::Values,
            DC::NegativeConductance,
            Some(11),
            Some(invalid.to_bits()),
        );
    }
    let vv = j
        .import_f64(&[-2., 2., 1., 0., 0., 2., 2., -2., 3., 4., -4., 4.], &NO)
        .unwrap()
        .0;
    let (a, ar) = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vv, &NO)
        .unwrap();
    let (b, br) = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &vv, &NO)
        .unwrap();
    let mut bd = br.descriptor;
    bd.schema_version = 2;
    assert_eq!(bd, ar.descriptor);
    assert_eq!(ar.metadata_work, br.metadata_work);
    assert_eq!(ar.scan_work, br.scan_work);
    let (qa, _) = j
        .sample_native_mna_drive_pwl_v1(&permit, &a, 5., &NO)
        .unwrap();
    let (qb, _) = j
        .sample_native_mna_drive_pwl_v1(&permit, &b, 5., &NO)
        .unwrap();
    assert_eq!(raw(qa.values()), raw(&[3., -3., 3.5]));
    assert_eq!(raw(qa.values()), raw(qb.values()));
}
#[test]
fn positive_minsub_midpoint_erasure_not_open() {
    let l = limits();
    let (ctx, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2.], &NO).unwrap().0;
    for zero in [0., -0.] {
        let v = j.import_f64(&[f64::from_bits(1), zero], &NO).unwrap().0;
        let (pr, _) = j
            .bind_native_mna_drive_program_v3(&s, &o, &tm, &v, &NO)
            .unwrap();
        let (q, _) = j.sample_native_mna_drive_program_v1(&pr, 2., &NO).unwrap();
        assert_eq!(q.values()[0].to_bits(), zero.to_bits());
        let b = ctx.snapshot().unwrap();
        let e = j
            .sample_native_mna_drive_pwl_v1(&permit, &pr, 1., &NO)
            .unwrap_err();
        let NativeMnaDrivePwlErrorV1::Interpolation(e) = e else {
            panic!("real Erasure")
        };
        assert_eq!(e.stage, NativeMnaDrivePwlStageV1::Initialize);
        assert_eq!(
            e.cause,
            NativeMnaDrivePwlCauseV1::Erasure {
                index: 0,
                left_bits: 1,
                right_bits: zero.to_bits()
            }
        );
        assert_eq!(e.initialized_values, 0);
        unchanged(b, ctx.snapshot().unwrap(), false);
    }
    let v = j.import_f64(&[0., f64::from_bits(2)], &NO).unwrap().0;
    let (pr, _) = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &v, &NO)
        .unwrap();
    let (q, _) = j
        .sample_native_mna_drive_pwl_v1(&permit, &pr, 1., &NO)
        .unwrap();
    assert_eq!(q.values()[0].to_bits(), 1);
    let (foreign, _) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let other = foreign.open_job(l, &NO).unwrap();
    let fo = other.import_u64(&[0], &NO).unwrap().0;
    let e = j
        .bind_native_mna_drive_program_v3(&s, &fo, &tm, &v, &NO)
        .unwrap_err();
    assert_eq!(e.stage, NativeMnaDriveStageV1::Bind);
    assert!(matches!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            operand: DO::Ordinals,
            code: DC::ForeignContext,
            ..
        }
    ));
}
fn guard(e: NativeMnaDriveErrorV1) {
    assert_eq!(e.stage, NativeMnaDriveStageV1::Bind);
    assert_eq!(e.completed, NativeMnaDriveCompletedV1::default());
    assert_eq!(e.active_work, None);
    input(e, DO::Program, DC::OpenAdmissionRequired, None, Some(3));
}
fn rejected(e: NativeMnaDrivenAcceptanceErrorV1) {
    let NativeMnaDrivenAcceptanceErrorV1::Program { error } = e else {
        panic!("explicit schema3 prebind refusal")
    };
    guard(error);
}
#[inline(never)]
fn refuse_initial<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenPermitV1,
    s: &NativeMnaStructureV1<'j>,
    x: &PinnedF64V1<'j>,
    q: &NativeMnaDriveProgramV1<'_, 'j>,
) {
    rejected(
        j.accept_native_mna_driven_initial_v1(p, s, x, q, 0., gm(1), policy(), &NO)
            .unwrap_err(),
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn refuse_steps<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenPermitV1,
    s: &NativeMnaStructureV1<'j>,
    x: &PinnedF64V1<'j>,
    q: &NativeMnaDriveProgramV1<'_, 'j>,
    i: &NativeMnaDrivenAcceptedStateV1<'j>,
    b: &NativeMnaDrivenAcceptedStateV1<'j>,
    ctx: &ResourceContextV1,
) {
    let snap = ctx.snapshot().unwrap();
    rejected(
        j.accept_native_mna_driven_be_v1(p, s, x, q, i, 1., gm(1), policy(), &NO)
            .unwrap_err(),
    );
    unchanged(snap, ctx.snapshot().unwrap(), true);
    rejected(
        j.accept_native_mna_driven_bdf2_v1(p, s, x, q, b, i, 2., gm(1), policy(), &NO)
            .unwrap_err(),
    );
    unchanged(snap, ctx.snapshot().unwrap(), true);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn refuse_event<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenEventPermitV1,
    s: &NativeMnaStructureV1<'j>,
    x: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    prior: &NativeMnaDrivenAcceptedStateV1<'j>,
) {
    let e = j
        .accept_native_mna_driven_event_v1(p, s, x, old, right, prior, gm(1), policy(), &NO)
        .unwrap_err();
    let NativeMnaDrivenEventAcceptanceErrorV1::RightProgram { error } = e else {
        panic!("actual right schema3 prebind refusal")
    };
    guard(error);
}
#[test]
fn legacy_initial_be_bdf2_event_refuse_every_schema3_even_positive() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 1., 2., 3.], &NO).unwrap().0;
    let vl = j.import_f64(&[1.; 4], &NO).unwrap().0;
    let vz = j.import_f64(&[-0., 0., -0., 0.], &NO).unwrap().0;
    let vr = j.import_f64(&[2.; 4], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vl, &NO)
        .unwrap()
        .0;
    let pos = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &vl, &NO)
        .unwrap()
        .0;
    let zero = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &vz, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &vr, &NO)
        .unwrap()
        .0;
    let right2 = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vr, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[2.], &NO).unwrap().0;
    let ge = j.import_f64(&[1.], &NO).unwrap().0;
    let snap = ctx.snapshot().unwrap();
    for q in [&zero, &pos] {
        refuse_initial(&j, permit.driven_mut(), &s, &g, q);
        unchanged(snap, ctx.snapshot().unwrap(), true);
    }
    let (i, r) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g,
            &left,
            0.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(i.descriptor().state.lineage_id, 1);
    ph(r.acceptance.physical.physical, [4., 4., 0., 0., 0., 0.]);
    let (b, r) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &g,
            &left,
            &i,
            1.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(b.descriptor().state.lineage_id, 2);
    ph(r.acceptance.physical.physical, [4., 4., 0., 0., 0., 0.]);
    let ib = i.descriptor();
    let bb = b.descriptor();
    for q in [&zero, &pos] {
        refuse_steps(&j, permit.driven_mut(), &s, &g, q, &i, &b, &ctx);
    }
    assert_eq!(i.descriptor(), ib);
    assert_eq!(b.descriptor(), bb);
    let (f, r) = j
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &s,
            &g,
            &left,
            &b,
            &i,
            2.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(f.descriptor().state.lineage_id, 3);
    ph(
        r.acceptance.acceptance.physical.physical,
        [4., 4., 0., 0., 0., 0.],
    );
    let snap = ctx.snapshot().unwrap();
    let prior = f.descriptor();
    for q in [&zero, &right] {
        refuse_event(&j, &mut permit, &s, &ge, &left, q, &f);
        unchanged(snap, ctx.snapshot().unwrap(), true);
    }
    assert_eq!(f.descriptor(), prior);
    let (e, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &left,
            &right2,
            &f,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(e.descriptor().state.lineage_id, 4);
    assert_eq!(e.descriptor().state.predecessor_lineage_id, Some(3));
    assert_eq!(e.descriptor().state.time_bits, prior.state.time_bits);
    assert_eq!(e.descriptor().state.h_bits, None);
    assert_eq!(e.descriptor().program, right2.descriptor());
    assert_eq!(e.as_slice(), [1.]);
    ph(
        r.acceptance.acceptance.physical.physical,
        [2., 2., 0., 0., 0., 0.],
    );
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
}
#[test]
fn genuine_open_base_still_refuses_old_acceptance_even_positive_override() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[-0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    assert!(a.descriptor().source.has_open_conductance);
    assert!(b.descriptor().source.has_open_conductance);
    let guess = j.import_f64(&[0.], &NO).unwrap().0;
    for q in [&a, &b] {
        let before = ctx.snapshot().unwrap();
        let e = j
            .accept_native_mna_driven_initial_v1(
                permit.driven_mut(),
                &s,
                &guess,
                q,
                0.,
                gm(1),
                policy(),
                &NO,
            )
            .unwrap_err();
        let NativeMnaDrivenAcceptanceErrorV1::Acceptance {
            error,
            sample: None,
        } = e
        else {
            panic!("actual base-open rule first")
        };
        assert!(matches!(
            error.cause,
            NativeMnaInitialAcceptanceCauseV1::Input {
                operand: NativeMnaInitialAcceptanceOperandV1::Structure,
                code: NativeMnaInitialAcceptanceCodeV1::OpenAdmissionRequired,
                ..
            }
        ));
        unchanged(before, ctx.snapshot().unwrap(), true);
    }
    assert_eq!(p.as_slice()[0].to_bits(), (-0_f64).to_bits());
}
#[test]
#[ignore = "real 100k independently checked conductance row samples"]
fn actual_100k_sparse_selected_conductance_table() {
    const N: u64 = 100_000;
    let l = limits();
    let (ctx, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let mut tt = Vec::new();
    let mut pp = Vec::new();
    let mut oo = Vec::new();
    for k in 0..N {
        tt.extend_from_slice(&[10, k, k + 1, X, X, 2, k + 1, k, X, X]);
        pp.extend_from_slice(&[1., 0.]);
        oo.push(2 * k);
    }
    let t = j.import_u64(&tt, &NO).unwrap().0;
    let p = j.import_f64(&pp, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&oo, &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2., 4.], &NO).unwrap().0;
    let mut a = Vec::new();
    for knot in 0..3 {
        for k in 0..N {
            a.push(match (k % 4, knot) {
                (0, _) => -0.,
                (1, 0) => -0.,
                (1, _) => 0.,
                (2, 0) => 0.,
                (2, 1) => 2.,
                (2, _) => 4.,
                (3, 0) => 2.,
                (3, 1) => 4.,
                _ => 6.,
            });
        }
    }
    let v = j.import_f64(&a, &NO).unwrap().0;
    let (pr, r) = j
        .bind_native_mna_drive_program_v3(&s, &o, &tm, &v, &NO)
        .unwrap();
    assert_eq!(r.descriptor.schema_version, 3);
    assert_eq!(r.descriptor.source_count, N);
    assert_eq!(r.descriptor.value_count, N * 3);
    assert_eq!(
        r.scan_work.authorized,
        16 * u128::from(N) + 8 * 3 + 9 * 3 * u128::from(N)
    );
    let before = ctx.snapshot().unwrap();
    let (q, r) = j.sample_native_mna_drive_program_v1(&pr, 2., &NO).unwrap();
    assert!(std::ptr::eq(
        q.values(),
        &v.as_slice()[N as usize..2 * N as usize]
    ));
    assert_eq!(r.descriptor.program, pr.descriptor());
    assert_eq!(raw(q.values()), raw(&a[N as usize..2 * N as usize]));
    unchanged(before, ctx.snapshot().unwrap(), false);
    for (time, expected) in [(1., [-0_f64, 0., 1., 3.]), (3., [-0., 0., 3., 5.])] {
        let before = ctx.snapshot().unwrap();
        let (q, r) = j
            .sample_native_mna_drive_pwl_v1(&permit, &pr, time, &NO)
            .unwrap();
        let NativeMnaDrivePwlReceiptV1::Interpolated(r) = r else {
            panic!("actual 100k allocation")
        };
        assert_eq!(r.descriptor.program, pr.descriptor());
        assert_eq!(r.initialized_values, N);
        assert_eq!(r.interpolation_work.authorized, 512 * u128::from(N));
        assert_eq!(q.values().len(), N as usize);
        assert_eq!(q.record_ordinals(), oo);
        for (i, x) in q.values().iter().enumerate() {
            assert_eq!(x.to_bits(), expected[i % 4].to_bits());
        }
        assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners + 1);
        drop(q);
        unchanged(before, ctx.snapshot().unwrap(), false);
    }
    assert_eq!(raw(pr.values()), raw(&a));
    assert_eq!(p.as_slice(), pp);
}
