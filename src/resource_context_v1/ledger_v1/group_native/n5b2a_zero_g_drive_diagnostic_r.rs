//! Independent N5b2a actual private diagnostic path, integrate as group_native child.
use super::context_mna_drive::{DriveEndpoint, DriveLane, DrivenSeal};
use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 8 << 20,
        work_credits: 10_000_000,
        payload_bytes: 2 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 64,
        pins: 96,
        reservations: 32,
        metadata_bytes: 3_000_000,
    }
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
#[inline(never)]
fn actual_diagnostic(positive: bool, time: f64) {
    let l = limits();
    let (c, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let n = if positive { 1 } else { 2 };
    let tag = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let base = if positive { -0f64 } else { 1. };
    let selected = if positive { 2. } else { -0f64 };
    let p = j.import_f64(&[base], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(n, &tag, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    assert_eq!(st.receipt().source.has_open_conductance, positive);
    let x = j
        .import_f64(
            if positive {
                &[0.][..]
            } else {
                &[f64::MAX, -f64::MAX][..]
            },
            &NO,
        )
        .unwrap()
        .0;
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[selected, selected], &NO).unwrap().0;
    let (program, _) = j
        .bind_native_mna_drive_program_v3(&st, &o, &t, &v, &NO)
        .unwrap();
    let before = live(&c);
    {
        let (sample, sr) = j
            .sample_native_mna_drive_pwl_v1(&permit, &program, time, &NO)
            .unwrap();
        assert_eq!(sample.values()[0].to_bits(), selected.to_bits());
        if time == 0. {
            assert!(matches!(sr, NativeMnaDrivePwlReceiptV1::Exact(_)));
            assert!(std::ptr::eq(sample.values(), &v.as_slice()[0..1]));
            assert_eq!(live(&c), before);
        } else {
            assert!(
                matches!(sr,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.actual_capacity_bytes==8&&r.interpolation_work.authorized==512)
            );
            assert_eq!(live(&c).0, before.0 + 8);
            assert_eq!(live(&c).2, before.2 + 1);
        }
        let row_live = live(&c);
        let endpoint = DriveEndpoint::new(&sample);
        let seal = DrivenSeal(&endpoint);
        fn cost<D: DriveLane>(_: D) -> u64 {
            D::COST
        }
        assert_eq!(cost(seal), 8);
        let mode = NativeMnaEvaluationModeV1::Initial;
        let eval_before = c.snapshot().unwrap();
        let parts = j.evaluate_parts_lane(&st, &x, mode, seal, &NO).unwrap();
        let vw = parts.view(&st, &x, mode);
        let er = vw.receipt();
        assert_eq!(
            c.snapshot().unwrap().work_spent - eval_before.work_spent,
            er.work.prepaid
        );
        assert_eq!(vw.descriptor_ref().source, st.receipt().source);
        assert!(vw.residual().as_slice().iter().all(|x| *x == 0.));
        assert_eq!(vw.descriptor_ref().numeric_nnz, u64::from(positive));
        if positive {
            assert_eq!(vw.jacobian_values().as_slice(), &[2.]);
        } else {
            assert!(vw.jacobian_values().as_slice().is_empty());
        }
        let after_eval = live(&c);
        let observed = Rc::new(Cell::new(0));
        let count = observed.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| {
                if let TestPoint::NativeMnaVoltageGaugeDeviceRead {
                    record,
                    tag,
                    parameter_offset,
                    raw_base_bits,
                    effective_bits,
                    mode,
                } = point
                {
                    assert_eq!(
                        (
                            record,
                            tag,
                            parameter_offset,
                            raw_base_bits,
                            effective_bits,
                            mode
                        ),
                        (
                            0,
                            10,
                            0,
                            base.to_bits(),
                            selected.to_bits(),
                            NativeMnaEvaluationMethodV1::Initial
                        )
                    );
                    count.set(count.get() + 1);
                }
            }));
        });
        let b = c.snapshot().unwrap();
        let gauge = j.gauge_mna_view(vw, &NO).unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(observed.get(), 1);
        assert_eq!(
            c.snapshot().unwrap().work_spent - b.work_spent,
            gauge.work.prepaid
        );
        assert_eq!(gauge.descriptor, *vw.descriptor_ref());
        assert_eq!(
            (
                gauge.records_scanned,
                gauge.open_devices,
                gauge.constraint_edges
            ),
            (1, u64::from(!positive), u64::from(positive))
        );
        assert_eq!(gauge.work.barriers, 2);
        assert_eq!(
            gauge.requested_bytes,
            [8 * u128::from(n + 1), u128::from(n + 1)]
        );
        if positive {
            assert!(matches!(
                gauge.outcome,
                NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
            ));
        } else {
            assert!(matches!(
                gauge.outcome,
                NativeMnaVoltageGaugeOutcomeV1::Floating { node: 0, .. }
            ));
        }
        assert_eq!(live(&c), after_eval);
        let b = c.snapshot().unwrap();
        let physical = j.audit_mna_physical_view(vw, &NO).unwrap();
        assert_eq!(physical.descriptor, *vw.descriptor_ref());
        assert_eq!(
            c.snapshot().unwrap().work_spent - b.work_spent,
            physical.work.prepaid
        );
        assert_eq!(physical.physical.max_kcl_a, 0.);
        assert_eq!(physical.physical.source_delivered_w, 0.);
        assert_eq!(physical.physical.resistor_absorbed_w, 0.);
        assert_eq!(physical.physical.power_balance_w, 0.);
        assert!(physical.physical.energy.is_none());
        assert_eq!(live(&c), after_eval);
        drop(parts);
        assert_eq!(live(&c), row_live);
    }
    assert_eq!(live(&c), before);
    assert_eq!(src.parameters().as_slice()[0].to_bits(), base.to_bits());
    assert_eq!(
        x.as_slice(),
        if positive {
            &[0.][..]
        } else {
            &[f64::MAX, -f64::MAX][..]
        }
    );
}
#[test]
fn n5b2a_r_actual_driven_diagnostic_no_fake_open_voltage() {
    for p in [false, true] {
        for time in [0., 1.] {
            actual_diagnostic(p, time);
        }
    }
}
#[test]
fn n5b2a_r_actual_zero_interpolation_cancel_before_data() {
    let l = limits();
    let (c, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let times = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vals = j.import_f64(&[-0., -0.], &NO).unwrap().0;
    let (program, _) = j
        .bind_native_mna_drive_program_v3(&st, &o, &times, &vals, &NO)
        .unwrap();
    let before = live(&c);
    let b = c.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::MnaDrivePwlAfterInterpolateAction {
                index: 0,
                cost: 512,
                work,
            } => {
                assert_eq!((work.authorized, work.prepaid), (512, 512));
                f.store(true, Ordering::SeqCst);
            }
            TestPoint::MnaDrivePwlBeforeInterpolateData { .. } => {
                panic!("cancelled actual row data read")
            }
            _ => {}
        }));
    });
    let result = j.sample_native_mna_drive_pwl_v1(&permit, &program, 1., &flag);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let Err(NativeMnaDrivePwlErrorV1::Interpolation(e)) = result else {
        panic!("actual interpolation cancellation")
    };
    assert_eq!(e.stage, NativeMnaDrivePwlStageV1::Initialize);
    assert!(
        matches!(e.cause,NativeMnaDrivePwlCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(e.initialized_values, 0);
    assert_eq!(e.actual_capacity_bytes, Some(8));
    assert_eq!(e.interpolation_work.authorized, 512);
    assert_eq!(
        c.snapshot().unwrap().work_spent - b.work_spent,
        e.time_validation.prepaid + e.lookup_work.prepaid + e.interpolation_work.prepaid
    );
    assert_eq!(live(&c), before);
}
