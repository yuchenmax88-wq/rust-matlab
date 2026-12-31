// Independent authored exact F/Fsum/J and physical voltage-law checks for tag 7.
// Tests use existing public shared evaluator, not product stamp generator or solver.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn context() -> (ResourceContextV1, ResourceLimitsV1) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let context = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    (context, limits)
}
fn check_view(
    e: &NativeMnaEvaluationV1<'_>,
    f: &[f64],
    dense: &[&[f64]],
    units: &[NativeMnaResidualUnitV1],
) {
    assert_eq!(e.residual().as_slice(), f);
    assert!(e.residual_sum_error().as_slice().iter().all(|v| *v == 0.));
    assert_eq!(e.residual_sum_error().as_slice().len(), f.len());
    let p = e.col_ptr().as_slice();
    let r = e.row_idx().as_slice();
    let vals = e.jacobian_values().as_slice();
    assert_eq!(p.len(), f.len() + 1);
    assert_eq!(r.len(), vals.len());
    assert_eq!(p[f.len()] as usize, r.len());
    assert_eq!(p[0], 0);
    let mut actual = vec![vec![0.; f.len()]; f.len()];
    for col in 0..f.len() {
        let (lo, hi) = (p[col] as usize, p[col + 1] as usize);
        assert!(r[lo..hi].windows(2).all(|q| q[0] < q[1]));
        for k in lo..hi {
            actual[r[k] as usize][col] = vals[k];
        }
    }
    for (row, want) in dense.iter().enumerate() {
        assert_eq!(actual[row].as_slice(), *want, "row {row}");
        assert_eq!(e.row_unit(row as u64), Some(units[row]));
    }
}
#[test]
fn overlap_stamp_dedup_and_actual_voltage_law() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Source V1=1, output resistor 1 ohm, VCVS equation V0=2(V0−V1).
    // Overlap changes derivative dF3/dV0 from +1−2 to -1. Sense current zero.
    let rec = job
        .import_u64(&[1, 1, 2, X, X, 7, 0, 2, 0, 1, 0, 0, 2, X, X], &NO)
        .unwrap()
        .0;
    let par = job.import_f64(&[1., 2., 1.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(2, &rec, &par, &NO).unwrap();
    let structure = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = job.import_f64(&[3., 1., -0.25, -2.], &NO).unwrap().0;
    let dense: &[&[f64]] = &[
        &[1., 0., 0., 1.],
        &[0., 0., 1., 0.],
        &[0., 1., 0., 0.],
        &[-1., 2., 0., 0.],
    ];
    use NativeMnaEvaluationModeV1 as M;
    use NativeMnaResidualUnitV1 as U;
    for mode in [
        M::Static,
        M::Initial,
        M::BackwardEuler {
            h: 1.,
            previous: &x,
        },
        M::Bdf2 {
            h: 1.,
            previous_h: 1.,
            previous: &x,
            older: &x,
        },
    ] {
        let e = job
            .evaluate_native_mna_mode_v1(&structure, &x, mode, &NO)
            .unwrap();
        check_view(
            &e,
            &[1., -0.25, 0., -1.],
            dense,
            &[U::Ampere, U::Ampere, U::Volt, U::Volt],
        );
    }
    // KCL exactly balanced, independent rail law satisfied, but VCVS
    // constraint deliberately incorrect; physical audit must reject real trial.
    let wrong = job.import_f64(&[3., 1., 0., -3.], &NO).unwrap().0;
    let ev = job
        .evaluate_native_mna_mode_v1(&structure, &wrong, M::Initial, &NO)
        .unwrap();
    check_view(
        &ev,
        &[0., 0., 0., -1.],
        dense,
        &[U::Ampere, U::Ampere, U::Volt, U::Volt],
    );
    let err = job.audit_native_mna_physical_v1(&ev, &NO).unwrap_err();
    assert_eq!(err.stage, NativeMnaPhysicalAuditStageV1::Device);
    assert_eq!(err.index, Some(1));
    assert!(matches!(
        err.cause,
        NativeMnaPhysicalAuditCauseV1::VoltageSourceLaw { .. }
    ));
    drop(ev);
    let exact = job.import_f64(&[2., 1., 0., -2.], &NO).unwrap().0;
    let ev = job
        .evaluate_native_mna_mode_v1(&structure, &exact, M::Initial, &NO)
        .unwrap();
    check_view(
        &ev,
        &[0.; 4],
        dense,
        &[U::Ampere, U::Ampere, U::Volt, U::Volt],
    );
    let p = job.audit_native_mna_physical_v1(&ev, &NO).unwrap().physical;
    assert_eq!(
        (
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.max_kcl_a,
            p.power_balance_w
        ),
        (4., 4., 0., 0.)
    );
    assert_eq!(p.max_voltage_source_relative, 0.);
}
#[test]
fn mixed_storage_modes_exact_perturbed_views() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Separate rail 2 V, VCVS gain 2, R=2 ohm, C=1 F, L=1/2 H.
    // Order: V independent, VCVS, R, C, L. Branch indices 2,3,4,5.
    let rec = job
        .import_u64(
            &[
                1, 1, 2, X, X, 7, 0, 2, 1, 2, 0, 0, 2, X, X, 4, 0, 2, X, X, 5, 0, 2, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let par = job
        .import_f64(&[2., 2., 2., 1., 2., 0.5, 1.], &NO)
        .unwrap()
        .0;
    let src = job.bind_native_mna_source_v1(2, &rec, &par, &NO).unwrap();
    let structure = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = job
        .import_f64(&[3., 2., 0.25, -4., 0.75, 1.5], &NO)
        .unwrap()
        .0;
    let previous = job.import_f64(&[2., 2., 0., 0., 0., 1.], &NO).unwrap().0;
    let older = job.import_f64(&[0., 2., 0., 0., 0., -0.5], &NO).unwrap().0;
    use NativeMnaEvaluationModeV1 as M;
    use NativeMnaResidualUnitV1 as U;
    let fixed: &[&[f64]] = &[
        &[0.5, 0., 0., 1., 1., 1.],
        &[0., 0., 1., 0., 0., 0.],
        &[0., 1., 0., 0., 0., 0.],
        &[1., -2., 0., 0., 0., 0.],
    ];
    let modes = [
        (
            M::Initial,
            [1., 0.5],
            [[1., 0., 0., 0., 0., 0.], [0., 0., 0., 0., 0., 1.]],
            [U::Volt, U::Ampere],
        ),
        (
            M::BackwardEuler {
                h: 1.,
                previous: &previous,
            },
            [-0.25, 2.75],
            [[-1., 0., 0., 0., 1., 0.], [1., 0., 0., 0., 0., -0.5]],
            [U::Ampere, U::Volt],
        ),
        (
            M::Bdf2 {
                h: 1.,
                previous_h: 1.,
                previous: &previous,
                older: &older,
            },
            [0.25, 3.],
            [[-1.5, 0., 0., 0., 1., 0.], [1., 0., 0., 0., 0., -0.75]],
            [U::Ampere, U::Volt],
        ),
    ];
    for (mode, last, rows, u) in modes {
        let e = job
            .evaluate_native_mna_mode_v1(&structure, &x, mode, &NO)
            .unwrap();
        let mut f = vec![-0.25, 0.25, 0., -1.];
        f.extend(last);
        let mut dense = fixed.to_vec();
        dense.push(&rows[0]);
        dense.push(&rows[1]);
        check_view(
            &e,
            &f,
            &dense,
            &[U::Ampere, U::Ampere, U::Volt, U::Volt, u[0], u[1]],
        );
    }
}
