//! Additional independent N2d9 R2 physical aggregation regression, not a
//! modification of the original 100k known-equilibrium fixture or tolerance.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const N: u64 = 4096;
const V: f64 = 0.25;
const IS: f64 = 1. / 16.;
const NVT: f64 = 1.;
const BRANCH: f64 = f64::from_bits(0xbfd122d78f0fa062);
const ABS_BRANCH: f64 = f64::from_bits(0x3fcdba50e1e0bf3d);
const EXPECT_SOURCE: f64 = f64::from_bits(0x407122d78f0fa062);
const EXPECT_RESISTOR: f64 = 256.;
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    );
}
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 5_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn release(ctx: &ResourceContextV1) {
    let s = ctx.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_reservations,
            s.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
}
#[test]
fn actual_signed_diodes_categories_precise_and_record_order_independent() {
    let l = limits();
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 2_000_000,
        },
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    use NativeMnaEvaluationModeV1 as M;
    // Independent mathematical law at V=1/4, Is=1/16, nVT=1.
    // Actual single-device receipt is also captured to separate a platform
    // law-rounding difference from repeated-category aggregation error.
    let one_diode = {
        let rec = job
            .import_u64(&[1, 0, 1, X, X, 0, 0, 1, X, X, 6, 0, 1, X, X], &NO)
            .unwrap()
            .0;
        let par = job.import_f64(&[V, 1., IS, NVT], &NO).unwrap().0;
        let src = job.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let st = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let x = job.import_f64(&[V, BRANCH], &NO).unwrap().0;
        let ev = job
            .evaluate_native_mna_mode_v1(&st, &x, M::Initial, &NO)
            .unwrap();
        let p = job.audit_native_mna_physical_v1(&ev, &NO).unwrap().physical;
        let d = p.diode.unwrap();
        assert_eq!(d.device_count, 1);
        near(d.absorbed_w, 0.004437897135745961);
        d.absorbed_w
    };
    release(&ctx);
    let exact_diode_center = (N as f64) * one_diode;
    near(exact_diode_center, 18.177626668015456);
    // Both net source category signs: even clamp delivers, odd clamp
    // absorbs while independent current source injects 1/2 A. Each
    // resistor consumes 1/16 W, every diode has same measured power.
    // The exact dyadic sum of literal rounded source powers is fixed in
    // EXPECT_SOURCE above, independently constructed in aggregate_oracle.py.
    for reverse in [false, true] {
        let mut records = Vec::new();
        let mut params = Vec::new();
        let mut iterate = vec![V; N as usize];
        for j in 0..N {
            let k = if reverse { N - 1 - j } else { j };
            let odd = k % 2 == 1;
            if reverse && odd {
                records.extend([2, N, k, X, X]);
                params.push(0.5);
            }
            records.extend([1, k, N, X, X, 0, k, N, X, X, 6, k, N, X, X]);
            params.extend([V, 1., IS, NVT]);
            if !reverse && odd {
                records.extend([2, N, k, X, X]);
                params.push(0.5);
            }
            iterate.push(if odd { ABS_BRANCH } else { BRANCH });
        }
        // Connected chain, zero current in inter-node resistors.
        for k in 1..N {
            records.extend([0, k - 1, k, X, X]);
            params.push(1.);
        }
        let rr = job.import_u64(&records, &NO).unwrap().0;
        let pp = job.import_f64(&params, &NO).unwrap().0;
        let src = job.bind_native_mna_source_v1(N, &rr, &pp, &NO).unwrap();
        let st = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let x = job.import_f64(&iterate, &NO).unwrap().0;
        for mode in [
            M::Initial,
            M::BackwardEuler {
                h: 0.5,
                previous: &x,
            },
            M::Bdf2 {
                h: 0.5,
                previous_h: 0.5,
                previous: &x,
                older: &x,
            },
        ] {
            let ev = job.evaluate_native_mna_mode_v1(&st, &x, mode, &NO).unwrap();
            let p = job.audit_native_mna_physical_v1(&ev, &NO).unwrap().physical;
            let d = p.diode.unwrap();
            assert_eq!(d.device_count, N);
            assert_eq!(
                p.source_delivered_w.to_bits(),
                EXPECT_SOURCE.to_bits(),
                "signed category center"
            );
            assert_eq!(
                p.resistor_absorbed_w.to_bits(),
                EXPECT_RESISTOR.to_bits(),
                "resistor center"
            );
            assert_eq!(
                d.absorbed_w.to_bits(),
                exact_diode_center.to_bits(),
                "actual repeated diode center"
            );
            assert!(
                p.max_kcl_relative <= 64. * f64::EPSILON
                    && p.max_voltage_source_relative <= 64. * f64::EPSILON
                    && p.max_storage_relative <= 64. * f64::EPSILON
            );
            assert!(
                p.power_balance_w.abs()
                    <= 64.
                        * f64::EPSILON
                        * (p.source_delivered_w.abs()
                            + p.resistor_absorbed_w.abs()
                            + d.absorbed_w.abs())
            );
            match (mode, p.energy) {
                (M::Initial, None) => assert_eq!(d.interval_work_j, None),
                (M::BackwardEuler { .. }, Some(NativeRlcIntervalEnergyV1::BackwardEuler(e))) => {
                    assert_eq!(e.source_work_j.to_bits(), (EXPECT_SOURCE * 0.5).to_bits());
                    assert_eq!(
                        e.resistor_work_j.to_bits(),
                        (EXPECT_RESISTOR * 0.5).to_bits()
                    );
                    assert_eq!(
                        d.interval_work_j.unwrap().to_bits(),
                        (exact_diode_center * 0.5).to_bits()
                    );
                    assert!(e.energy_balance_j.abs() <= e.energy_allowance_j);
                }
                (M::Bdf2 { .. }, Some(NativeRlcIntervalEnergyV1::Bdf2(e))) => {
                    assert_eq!(e.source_work_j.to_bits(), (EXPECT_SOURCE * 0.5).to_bits());
                    assert_eq!(
                        e.resistor_work_j.to_bits(),
                        (EXPECT_RESISTOR * 0.5).to_bits()
                    );
                    assert_eq!(
                        d.interval_work_j.unwrap().to_bits(),
                        (exact_diode_center * 0.5).to_bits()
                    );
                    assert!(e.energy_balance_j.abs() <= e.energy_allowance_j);
                }
                _ => panic!("unexpected physical energy mode"),
            }
            println!(
                "actual signed diode aggregate reverse={reverse} {:?} {:?}",
                ev.receipt().descriptor.mode,
                p
            );
        }
    }
    release(&ctx);
}
