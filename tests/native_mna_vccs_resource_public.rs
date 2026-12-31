// Independent public physical audit, not a live trajectory or numerical solve.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);
const WORK: u128 = 1_000_000;
const X: u64 = u64::MAX;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: WORK,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 64,
        reservations: 32,
        pins: 64,
        metadata_bytes: 1_000_000,
    }
}
#[test]
fn public_vccs_signed_source_exact_audit_work_and_one_short() {
    let request = ResourceRequestV1::ExplicitV1(limits(2));
    let quote = quote_resource_context_v1(request, slots()).unwrap();
    let mut s = slots();
    s.metadata_bytes = quote.metadata.metadata_bytes - 1;
    assert_eq!(
        quote_resource_context_v1(request, s).unwrap_err().code,
        ResourceLedgerCodeV1::MetadataLimit
    );
    s.metadata_bytes += 1;
    for short in [0u128, 1] {
        let c = create_resource_context_v1(request, s, &NO).unwrap();
        assert_eq!(c.metadata_quote(), quote.metadata);
        let job = c.open_job(limits(1), &NO).unwrap();
        let other = c.open_job(limits(1), &NO).unwrap();
        {
            // R and C at node0. VCCS orientation node0->ground and separate
            // unloaded sense rail node1->ground, gain1 S. Rail source 1 V.
            // C initial2 V, so i_C=-3A. VCCS absorbs +2W, R +4W, C -6W,
            // and ideal net delivered is -2W (no rail source current).
            let records = job
                .import_u64(
                    &[0, 0, 2, X, X, 4, 0, 2, X, X, 3, 0, 2, 1, 2, 1, 1, 2, X, X],
                    &NO,
                )
                .unwrap()
                .0;
            let params = job.import_f64(&[1., 1., 2., 1., 1.], &NO).unwrap().0;
            let source = job
                .bind_native_mna_source_v1(2, &records, &params, &NO)
                .unwrap();
            let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
            let x = job.import_f64(&[2., 1., -3., 0.], &NO).unwrap().0;
            let e = job
                .evaluate_native_mna_mode_v1(
                    &structure,
                    &x,
                    NativeMnaEvaluationModeV1::Initial,
                    &NO,
                )
                .unwrap();
            let total = 4 * 16 + 3 * 2 + 4 * 256 + 16 + 1;
            let snapshot = c.snapshot().unwrap();
            other
                .debit_work(WORK - snapshot.work_spent - total + short, &NO)
                .unwrap();
            let before = c.snapshot().unwrap();
            let job_before = job.snapshot().unwrap();
            let result = job.audit_native_mna_physical_v1(&e, &NO);
            let paid = if short == 0 {
                let r = result.unwrap();
                assert_eq!(r.work.authorized, total);
                assert_eq!(r.work.actions, 14); // 4 source, 2 init, 4 device, 1 ctrl, 2 KCL, 1 balance
                assert_eq!(r.work.prepaid, total);
                assert_eq!(r.work.barriers, 1);
                assert_eq!(r.requested_bytes, [64, 16]);
                assert_eq!(r.actual_capacity_bytes, [64, 16]);
                assert_eq!(
                    (
                        r.physical.source_delivered_w,
                        r.physical.resistor_absorbed_w,
                        r.physical.capacitor_absorbed_w,
                        r.physical.capacitor_stored_j,
                        r.physical.max_kcl_a,
                        r.physical.power_balance_w
                    ),
                    (-2., 4., -6., 2., 0., 0.)
                );
                r.work.prepaid
            } else {
                let err = result.unwrap_err();
                assert_eq!(err.stage, NativeMnaPhysicalAuditStageV1::AuditAdmit);
                assert!(
                    matches!(err.cause,NativeMnaPhysicalAuditCauseV1::Native{error,..} if error.code==ResourceLedgerCodeV1::WorkLimit)
                );
                assert_eq!(err.work.authorized, 64);
                assert_eq!(err.actual_capacity_bytes, [None, None]);
                assert_eq!(err.requested_bytes, [64, 16]);
                err.work.prepaid
            };
            let after = c.snapshot().unwrap();
            let job_after = job.snapshot().unwrap();
            assert_eq!(after.work_spent - before.work_spent, paid);
            assert_eq!(job_after.work_spent - job_before.work_spent, paid);
            assert_eq!(
                (
                    after.committed_bytes,
                    after.pending_bytes,
                    after.live_owners,
                    after.live_pin_slots,
                    after.live_reservations
                ),
                (
                    before.committed_bytes,
                    before.pending_bytes,
                    before.live_owners,
                    before.live_pin_slots,
                    before.live_reservations
                )
            );
            assert_eq!(
                after.allocator_attempts - before.allocator_attempts,
                if short == 0 { 2 } else { 0 }
            );
            assert_eq!(x.as_slice(), [2., 1., -3., 0.]);
        }
        let end = c.snapshot().unwrap();
        assert_eq!(
            (
                end.committed_bytes,
                end.pending_bytes,
                end.live_owners,
                end.live_reservations,
                end.live_pin_slots
            ),
            (0, 0, 0, 0, 0)
        );
    }
}
#[test]
fn public_vccs_and_diode_share_physical_admission() {
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(1)), slots(), &NO).unwrap();
    let j = c.open_job(limits(1), &NO).unwrap();
    let records = j
        .import_u64(&[0, 0, 1, X, X, 3, 1, 0, 0, 1, 6, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = j.import_f64(&[1., 1., 1., 1.], &NO).unwrap().0;
    let source = j
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let structure = j.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&structure, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    let before = c.snapshot().unwrap();
    let receipt = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
    assert_eq!(
        receipt.physical.diode,
        Some(NativeMnaDiodeContributionV1 {
            device_count: 1,
            absorbed_w: 0.,
            interval_work_j: None,
        })
    );
    assert_eq!(receipt.physical.resistor_absorbed_w, 0.);
    assert_eq!(receipt.physical.source_delivered_w, 0.);
    assert_eq!(receipt.physical.power_balance_w, 0.);
    assert_eq!(receipt.work.authorized, 1540);
    let after = c.snapshot().unwrap();
    assert_eq!(after.allocator_attempts, before.allocator_attempts + 2);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
}
