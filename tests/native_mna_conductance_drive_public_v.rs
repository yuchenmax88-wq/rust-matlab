//! N5a2 independent pre-code actual positive G drive and same-time Event.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type IM = NativeMnaEvaluationMethodV1;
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
#[test]
fn mixed_samples_positive_domain_and_v1_compatibility() {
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
    let tm = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[2., -1., 1., 4., 1., 3.], &NO).unwrap().0;
    input(
        j.bind_native_mna_drive_program_v1(&s, &o, &tm, &v, &NO)
            .unwrap_err(),
        DO::Ordinals,
        DC::UnsupportedDevice,
        Some(2),
        Some(10),
    );
    let (pr, r) = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap();
    assert_eq!(r.descriptor, pr.descriptor());
    assert_eq!(r.descriptor.schema_version, 2);
    assert_eq!(
        r.descriptor.drive_owner_ids,
        [o.owner_id(), tm.owner_id(), v.owner_id()]
    );
    assert_eq!(r.metadata_work.authorized, 64);
    assert_eq!(r.scan_work.authorized, 16 * 3 + 8 * 2 + 9 * 6);
    let before = ctx.snapshot().unwrap();
    let (ex, er) = j.sample_native_mna_drive_program_v1(&pr, 2., &NO).unwrap();
    assert_eq!(ex.descriptor(), er.descriptor);
    assert_eq!(ex.descriptor().program, pr.descriptor());
    assert!(std::ptr::eq(ex.values(), &v.as_slice()[3..]));
    assert_eq!(ex.values(), [4., 1., 3.]);
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    let (ip, ir) = j
        .sample_native_mna_drive_pwl_v1(&permit, &pr, 1., &NO)
        .unwrap();
    let (NativeMnaDrivePwlSampleV1::Interpolated(ip), NativeMnaDrivePwlReceiptV1::Interpolated(ir)) =
        (ip, ir)
    else {
        panic!("actual interpolation")
    };
    assert_eq!(ip.descriptor(), ir.descriptor);
    assert_eq!(ip.descriptor().program, pr.descriptor());
    assert_eq!(ir.interpolation_work.authorized, 1536);
    assert_eq!(ip.values(), [3., 0., 2.]);
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners + 1);
    drop(ip);
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    let old_o = j.import_u64(&[0, 2], &NO).unwrap().0;
    let old_v = j.import_f64(&[-0., -1., 4., 0.], &NO).unwrap().0;
    let (a, ar) = j
        .bind_native_mna_drive_program_v1(&s, &old_o, &tm, &old_v, &NO)
        .unwrap();
    let (b, br) = j
        .bind_native_mna_drive_program_v2(&s, &old_o, &tm, &old_v, &NO)
        .unwrap();
    assert_eq!(ar.descriptor.schema_version, 1);
    assert_eq!(br.descriptor.schema_version, 2);
    assert_eq!(ar.descriptor.drive_owner_ids, br.descriptor.drive_owner_ids);
    assert_eq!(ar.scan_work.authorized, 16 * 2 + 8 * 2 + 4);
    assert_eq!(br.scan_work.authorized, 16 * 2 + 8 * 2 + 9 * 4);
    for pr in [&a, &b] {
        let (q, r) = j.sample_native_mna_drive_program_v1(pr, 0., &NO).unwrap();
        assert_eq!(r.descriptor.program, pr.descriptor());
        assert_eq!(q.values()[0].to_bits(), (-0_f64).to_bits());
        assert_eq!(q.values()[1], -1.);
    }
    for invalid in [0., -0., -1.] {
        let tab = j
            .import_f64(&[2., -1., 1., 4., -3., invalid], &NO)
            .unwrap()
            .0;
        let e = j
            .bind_native_mna_drive_program_v2(&s, &o, &tm, &tab, &NO)
            .unwrap_err();
        assert_eq!(e.stage, NativeMnaDriveStageV1::Values);
        input(
            e,
            DO::Values,
            DC::NonPositiveConductance,
            Some(5),
            Some(invalid.to_bits()),
        );
    }
    for (n, tag) in [(1, 0), (3, 4)] {
        let o = j.import_u64(&[n], &NO).unwrap().0;
        let vv = j.import_f64(&[1., 2.], &NO).unwrap().0;
        input(
            j.bind_native_mna_drive_program_v2(&s, &o, &tm, &vv, &NO)
                .unwrap_err(),
            DO::Ordinals,
            DC::UnsupportedDevice,
            Some(0),
            Some(tag),
        );
    }
    let g = j.import_u64(&[4], &NO).unwrap().0;
    let m = f64::from_bits(1);
    let small = j.import_f64(&[m, f64::from_bits(2)], &NO).unwrap().0;
    let small = j
        .bind_native_mna_drive_program_v2(&s, &g, &tm, &small, &NO)
        .unwrap()
        .0;
    let (ex, _) = j
        .sample_native_mna_drive_program_v1(&small, 0., &NO)
        .unwrap();
    assert_eq!(ex.values()[0].to_bits(), 1);
    let (ip, _) = j
        .sample_native_mna_drive_pwl_v1(&permit, &small, 1., &NO)
        .unwrap();
    let NativeMnaDrivePwlSampleV1::Interpolated(ip) = ip else {
        panic!("minsub actual interior")
    };
    assert_eq!(ip.values()[0].to_bits(), 2);
}
#[test]
fn actual_rc_pwl_effective_parameter_not_base() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[4., 1., 1., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[0.25, 0.75], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    let g0 = j.import_f64(&[1., 1.75], &NO).unwrap().0;
    let g1 = j.import_f64(&[2., 1.], &NO).unwrap().0;
    let (i, ir) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g0,
            &pr,
            0.,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(i.as_slice(), g0.as_slice());
    ph(
        ir.acceptance.physical.physical,
        [2., 0.25, 1.75, 0., 0.5, 0.],
    );
    let (b, br) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &g1,
            &pr,
            &i,
            1.,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(b.as_slice(), g1.as_slice());
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = br.sample else {
        panic!("actual interior G row")
    };
    assert_eq!(sample.descriptor.program, pr.descriptor());
    assert_eq!(sample.interpolation_work.authorized, 512);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = br.acceptance.physical.physical.energy
    else {
        panic!("actual BE energy")
    };
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_be_damping_j
        ),
        (4., 2., 1.5, 0.5)
    );
    assert_eq!(b.descriptor().program, pr.descriptor());
    assert_eq!(
        b.descriptor().state.predecessor_lineage_id,
        Some(i.descriptor().state.lineage_id)
    );
    ph(br.acceptance.physical.physical, [4., 2., 2., 0., 2., 0.]);
    assert_eq!(
        br.acceptance.physical.history_owner_ids,
        [Some(i.values().owner_id()), None]
    );
}
#[test]
fn actual_non_ground_g_vi_event_and_restart() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(
            &[
                1, 0, 2, X, X, 10, 1, 2, X, X, 4, 0, 1, X, X, 5, 0, 2, X, X, 2, 2, 1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[3., 1., 1., 0., 1., 0., 1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(2, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let ord = j.import_u64(&[0, 1, 4], &NO).unwrap().0;
    let tl = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let vl = j.import_f64(&[2., 1., 0., 2., 1., 0.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&a, &ord, &tl, &vl, &NO)
        .unwrap()
        .0;
    let tr = j.import_f64(&[0., 2., 3.], &NO).unwrap().0;
    let vr = j
        .import_f64(&[2., 0.5, -3.5, 4., 0.5, 1.5, 4., 0.5, 1.5], &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v2(&a, &ord, &tr, &vr, &NO)
        .unwrap()
        .0;
    let g0 = j.import_f64(&[2., 2., -2., 2., 0.], &NO).unwrap().0;
    let g1 = j.import_f64(&[2., 1., -3., 1., 2.], &NO).unwrap().0;
    let ge = j.import_f64(&[3., 2., -4., 2., 2.], &NO).unwrap().0;
    let (i, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &a,
            &g0,
            &left,
            0.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    let (b, r) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &g1,
            &left,
            &i,
            1.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    ph(r.acceptance.physical.physical, [6., 1., 1., 4., 0.5, 2.]);
    let (ev, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &ge,
            &left,
            &right,
            &b,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(ev.as_slice(), ge.as_slice());
    let d = ev.descriptor();
    assert_eq!(d.state.method, IM::Event);
    assert_eq!(d.state.time_bits, b.descriptor().state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(
        d.state.predecessor_lineage_id,
        Some(b.descriptor().state.lineage_id)
    );
    assert_eq!(d.program, right.descriptor());
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(
        ev.as_slice()[0] - ev.as_slice()[1],
        b.as_slice()[0] - b.as_slice()[1]
    );
    assert_eq!(ev.as_slice()[4], b.as_slice()[4]);
    assert_eq!(
        r.acceptance.acceptance.physical.history_owner_ids,
        [Some(b.values().owner_id()), None]
    );
    ph(
        r.acceptance.acceptance.physical.physical,
        [10., 2., 2., 6., 0.5, 2.],
    );
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
    assert_eq!(
        r.acceptance.acceptance.initial_evaluation.coefficient_work,
        None
    );
    let next = j.import_f64(&[4., 3., -6., 0., 6.], &NO).unwrap().0;
    immediate_bdf_refuses(&j, permit.driven_mut(), &a, &next, &right, &ev, &b);
    let (be, br) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &next,
            &right,
            &ev,
            2.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(be.as_slice(), next.as_slice());
    assert_eq!(
        be.descriptor().state.predecessor_lineage_id,
        Some(d.state.lineage_id)
    );
    ph(
        br.acceptance.physical.physical,
        [28.5, 4.5, 0., 24., 0.5, 18.],
    );
    let next2 = j.import_f64(&[4., 3., -10., 0., 10.], &NO).unwrap().0;
    let (bdf, br) = j
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &a,
            &next2,
            &right,
            &be,
            &ev,
            3.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(bdf.as_slice(), next2.as_slice());
    assert_eq!(
        br.acceptance.acceptance.physical.history_owner_ids,
        [Some(be.values().owner_id()), Some(ev.values().owner_id())]
    );
    ph(
        br.acceptance.acceptance.physical.physical,
        [44.5, 4.5, 0., 40., 0.5, 50.],
    );
}
#[test]
fn same_pins_schema_rebind_is_not_event() {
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
    let o = j.import_u64(&[1], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let old = j
        .bind_native_mna_drive_program_v1(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    let new = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    assert_eq!(
        old.descriptor().drive_owner_ids,
        new.descriptor().drive_owner_ids
    );
    assert_ne!(
        old.descriptor().schema_version,
        new.descriptor().schema_version
    );
    let guess = j.import_f64(&[2.], &NO).unwrap().0;
    let (i, ir) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &guess,
            &old,
            0.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    ph(ir.acceptance.physical.physical, [4., 4., 0., 0., 0., 0.]);
    let before = i.descriptor();
    let owner = i.values().owner_id();
    let e = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &guess,
            &old,
            &new,
            &i,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenEventAcceptanceErrorV1::Lower {
        error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. },
    } = e
    else {
        panic!("same owner alias must refuse before Event")
    };
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::RightProgram,
            code: NativeMnaInitialAcceptanceCodeV1::SameProgram,
            ..
        }
    ));
    assert_eq!(i.descriptor(), before);
    assert_eq!(i.values().owner_id(), owner);
}
#[test]
fn genuine_positive_minsub_sample_can_refuse_erased_current() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[f64::from_bits(1); 2], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    let guess = j.import_f64(&[0.5], &NO).unwrap().0;
    let e = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &guess,
            &pr,
            0.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance {
        error,
        sample: Some(NativeMnaDrivePwlReceiptV1::Exact(sample)),
    } = e
    else {
        panic!("positive exact row must reach true evaluation")
    };
    assert_eq!(sample.descriptor.program, pr.descriptor());
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Evaluation(NativeMnaModeEvaluationErrorV1 {
            error: NativeMnaErrorV1::Physics {
                stage: NativeMnaStageV1::Stamp,
                code: NativeMnaEvaluationPhysicsCodeV1::Stamp,
                ..
            },
            ..
        })
    ));
}
#[test]
#[ignore = "actual 100k connected C-pair Event gate"]
fn actual_connected_100k_g_drive_event() {
    const N: u64 = 100_000;
    let mut l = limits();
    l.resident_bytes = 1 << 30;
    l.work_credits = 8_000_000_000;
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let mut raw = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    for k in 0..N {
        ord.push(k);
        raw.extend([10, k, N, X, X]);
        p.push(4.);
    }
    for k in 0..N {
        raw.extend([2, N, k, X, X]);
        p.push(if k % 2 == 0 { 2. } else { 1. });
    }
    for k in 0..N {
        raw.extend([10, k, (k + 2) % N, X, X]);
        p.push(1.);
    }
    for k in (0..N).step_by(2) {
        raw.extend([4, k, k + 1, X, X]);
        p.extend([1., 1.]);
    }
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    assert_eq!(s.receipt().source.nodes, N);
    assert_eq!(s.receipt().source.devices, 350_000);
    assert_eq!(s.receipt().source.unknowns, 150_000);
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let tm = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&vec![1.; 2 * N as usize], &NO).unwrap().0;
    let vr = j.import_f64(&vec![0.5; 2 * N as usize], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vr, &NO)
        .unwrap()
        .0;
    let mut old = vec![0.; 150_000];
    let mut new = vec![0.25; 150_000];
    for k in 0..N as usize {
        old[k] = if k % 2 == 0 { 2. } else { 1. };
        new[k] = if k % 2 == 0 { 3.5 } else { 2.5 };
    }
    let g0 = j.import_f64(&old, &NO).unwrap().0;
    let ge = j.import_f64(&new, &NO).unwrap().0;
    let (i, r) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g0,
            &left,
            0.,
            gm(150_000),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(i.as_slice(), old);
    ph(
        r.acceptance.physical.physical,
        [250_000., 250_000., 0., 0., 25_000., 0.],
    );
    let (b, r) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &s,
            &g0,
            &left,
            &i,
            1.,
            gm(150_000),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(b.as_slice(), old);
    ph(
        r.acceptance.physical.physical,
        [250_000., 250_000., 0., 0., 25_000., 0.],
    );
    assert_eq!(
        b.descriptor().state.predecessor_lineage_id,
        Some(i.descriptor().state.lineage_id)
    );
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.sample else {
        panic!("genuine 100k interpolated left row")
    };
    assert_eq!(sample.interpolation_work.authorized, 512 * u128::from(N));
    let (ev, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &s,
            &ge,
            &left,
            &right,
            &b,
            gm(150_000),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(ev.as_slice(), new);
    assert_eq!(
        ev.descriptor().state.time_bits,
        b.descriptor().state.time_bits
    );
    assert_eq!(ev.descriptor().state.h_bits, None);
    assert_eq!(
        ev.descriptor().state.predecessor_lineage_id,
        Some(b.descriptor().state.lineage_id)
    );
    assert_eq!(ev.descriptor().program, right.descriptor());
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(
        r.acceptance.acceptance.physical.history_owner_ids,
        [Some(b.values().owner_id()), None]
    );
    ph(
        r.acceptance.acceptance.physical.physical,
        [475_000., 462_500., 12_500., 0., 25_000., 0.],
    );
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.acceptance.sample else {
        panic!("genuine 100k right owned interior row")
    };
    assert_eq!(sample.descriptor.program, right.descriptor());
    assert_eq!(sample.interpolation_work.authorized, 512 * u128::from(N));
    assert_eq!(b.as_slice(), old);
}

#[inline(never)]
fn immediate_bdf_refuses<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenPermitV1,
    s: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &NativeMnaDrivenAcceptedStateV1<'j>,
    old: &NativeMnaDrivenAcceptedStateV1<'j>,
) {
    let e = j
        .accept_native_mna_driven_bdf2_v1(p, s, guess, right, ev, old, 2., gm(5), policy(), &NO)
        .unwrap_err();
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. } = e else {
        panic!("immediate BDF2 typed history refusal")
    };
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::PreviousState,
            code: NativeMnaInitialAcceptanceCodeV1::InvalidHistoryPhase,
            ..
        }
    ));
}
#[test]
fn positive_drive_bad_shape_order_foreign_authority() {
    let l = limits();
    let mut context_limits = l;
    context_limits.workers = 2;
    let (ctx, _) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(context_limits),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let tm = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[1., 2., 3., 4.], &NO).unwrap().0;
    let o = j.import_u64(&[0, 2], &NO).unwrap().0;
    input(
        j.bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
            .unwrap_err(),
        DO::Ordinals,
        DC::OutOfRange,
        Some(1),
        Some(2),
    );
    let o = j.import_u64(&[1, 0], &NO).unwrap().0;
    input(
        j.bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
            .unwrap_err(),
        DO::Ordinals,
        DC::NotIncreasing,
        Some(1),
        Some(0),
    );
    let o = j.import_u64(&[0, 1], &NO).unwrap().0;
    let bad_t = j.import_f64(&[1., 1.], &NO).unwrap().0;
    input(
        j.bind_native_mna_drive_program_v2(&s, &o, &bad_t, &v, &NO)
            .unwrap_err(),
        DO::Times,
        DC::NotIncreasing,
        Some(1),
        Some(1_f64.to_bits()),
    );
    let short = j.import_f64(&[1., 2., 3.], &NO).unwrap().0;
    let e = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &short, &NO)
        .unwrap_err();
    assert_eq!(e.stage, NativeMnaDriveStageV1::Metadata);
    assert!(matches!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            operand: DO::Values,
            code: DC::Shape,
            ..
        }
    ));
    let other = ctx.open_job(l, &NO).unwrap();
    let o2 = other.import_u64(&[0, 1], &NO).unwrap().0;
    let e = j
        .bind_native_mna_drive_program_v2(&s, &o2, &tm, &v, &NO)
        .unwrap_err();
    assert_eq!(e.stage, NativeMnaDriveStageV1::Bind);
    assert!(matches!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            operand: DO::Ordinals,
            code: DC::WrongJob,
            ..
        }
    ));
}
