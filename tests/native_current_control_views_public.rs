// Independent authored exact F/Fsum/J and physical current-controlled law checks for tags 8 and 9.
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
fn self_current_voltage_and_coupled_current_source_exact_views() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Authored self CCVS b0 relation v=2i, coupled CCCS injects i/2;
    // R=1, independent current injects 5. KCL v+i/2=5.
    let records = job
        .import_u64(
            &[9, 0, 1, 0, X, 8, 1, 0, 0, X, 0, 0, 1, X, X, 2, 1, 0, X, X],
            &NO,
        )
        .unwrap()
        .0;
    let params = job.import_f64(&[2., 0.5, 1., 5.], &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = job.import_f64(&[3., 1.], &NO).unwrap().0;
    let dense: &[&[f64]] = &[&[1., 0.5], &[1., -2.]];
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
            .evaluate_native_mna_mode_v1(&shape, &x, mode, &NO)
            .unwrap();
        check_view(&e, &[-1.5, 1.], dense, &[U::Ampere, U::Volt]);
        if matches!(mode, M::Static) {
            let err = job.audit_native_mna_physical_v1(&e, &NO).unwrap_err();
            assert!(matches!(
                err.cause,
                NativeMnaPhysicalAuditCauseV1::UnsupportedMode { .. }
            ));
        }
    }
    // KCL is again exact, but the true self CCVS voltage law is wrong.
    let wrong = job.import_f64(&[5., 0.], &NO).unwrap().0;
    let e = job
        .evaluate_native_mna_mode_v1(&shape, &wrong, M::Initial, &NO)
        .unwrap();
    check_view(&e, &[0., 5.], dense, &[U::Ampere, U::Volt]);
    let err = job.audit_native_mna_physical_v1(&e, &NO).unwrap_err();
    assert_eq!(err.stage, NativeMnaPhysicalAuditStageV1::Device);
    assert_eq!(err.index, Some(0));
    assert!(matches!(
        err.cause,
        NativeMnaPhysicalAuditCauseV1::VoltageSourceLaw { .. }
    ));
    drop(e);
    // Independent exact solution v=4, i=2. CCVS absorbs 8W;
    // CCCS delivers 4W, independent I delivers 20W; net source=16W.
    let exact = job.import_f64(&[4., 2.], &NO).unwrap().0;
    let e = job
        .evaluate_native_mna_mode_v1(&shape, &exact, M::Initial, &NO)
        .unwrap();
    check_view(&e, &[0.; 2], dense, &[U::Ampere, U::Volt]);
    let p = job.audit_native_mna_physical_v1(&e, &NO).unwrap().physical;
    assert_eq!(
        (
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.max_kcl_a,
            p.power_balance_w
        ),
        (16., 16., 0., 0.)
    );
    assert_eq!(p.max_voltage_source_relative, 0.);
}
#[test]
fn capacitor_and_inductor_branch_reference_exact_mode_views() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Branch order C b0, L b1, CCVS b2. CCCS injects 2*i_C; CCVS
    // has voltage 3*i_L (not 3*device or 3*node). R=2.
    let rec = job
        .import_u64(
            &[
                4, 0, 1, X, X, 5, 0, 1, X, X, 8, 1, 0, 0, X, 9, 0, 1, 1, X, 0, 0, 1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let par = job
        .import_f64(&[1., 2., 0.5, 1., 2., 3., 2.], &NO)
        .unwrap()
        .0;
    let src = job.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = job.import_f64(&[3., 0.75, 1.5, -2.], &NO).unwrap().0;
    let previous = job.import_f64(&[2., 0., 1., 0.], &NO).unwrap().0;
    let older = job.import_f64(&[0., 0., -0.5, 0.], &NO).unwrap().0;
    use NativeMnaEvaluationModeV1 as M;
    use NativeMnaResidualUnitV1 as U;
    let fixed0 = [0.5, -1., 1., 1.];
    let fixed3 = [1., 0., -3., 0.];
    let modes = [
        (
            M::Initial,
            [1., 0.5],
            [[1., 0., 0., 0.], [0., 0., 1., 0.]],
            [U::Volt, U::Ampere],
        ),
        (
            M::BackwardEuler {
                h: 1.,
                previous: &previous,
            },
            [-0.25, 2.75],
            [[-1., 1., 0., 0.], [1., 0., -0.5, 0.]],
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
            [[-1.5, 1., 0., 0.], [1., 0., -0.75, 0.]],
            [U::Ampere, U::Volt],
        ),
    ];
    for (mode, last, rows, u) in modes {
        let e = job
            .evaluate_native_mna_mode_v1(&shape, &x, mode, &NO)
            .unwrap();
        let dense: &[&[f64]] = &[&fixed0, &rows[0], &rows[1], &fixed3];
        check_view(
            &e,
            &[0.25, last[0], last[1], -1.5],
            dense,
            &[U::Ampere, u[0], u[1], U::Volt],
        );
    }
}
