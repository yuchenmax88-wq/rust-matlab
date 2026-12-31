//! Independent next-knot actual reads/provenance and exact paid oracle.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const WORK: u128 = 10_000_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: WORK,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers,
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
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
fn oracle(times: &[f64], q: f64) -> (u64, bool, Option<usize>, Option<usize>) {
    let (mut low, mut high) = (0, times.len());
    let mut n = 0;
    let mut cached_upper = None;
    while low < high {
        let i = low + (high - low) / 2;
        n += 1;
        let v = times[i];
        if v == q {
            let next = (i + 1 < times.len()).then_some(i + 1);
            return (n, next.is_some() && next != cached_upper, Some(i), next);
        }
        if v < q {
            low = i + 1;
        } else {
            cached_upper = Some(i);
            high = i;
        }
    }
    let upper = if low < times.len() { Some(low) } else { None };
    (n, false, low.checked_sub(1), upper)
}
fn direct(n: usize) {
    let (c, permit) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let (_foreign, foreign) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(1), &NO).unwrap();
    let other = c.open_job(limits(1), &NO).unwrap();
    {
        let x = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, x, x, 0, 0, 1, x, x], &NO)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let authored: Vec<f64> = if n == 5 {
            vec![-2., -0., 0.5, 2., 4.]
        } else {
            (0..n).map(|k| k as f64).collect()
        };
        let t = j.import_f64(&authored, &NO).unwrap().0;
        let amps = j.import_f64(&vec![1.; n], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &t, &amps, &NO)
            .unwrap();
        let base = live(&c);
        let k = n as u64;
        let ceiling = 8 * u128::from(u64::BITS - k.leading_zeros()) + 16;
        let probes = if n == 5 {
            vec![-2., 0., -0., 0.25, 0.5, 2., 4.]
        } else {
            vec![0., 0.25, (n / 2) as f64, n as f64 - 2.5, n as f64 - 1.]
        };
        for q in probes {
            let before = c.snapshot().unwrap();
            let expected = oracle(&authored, q);
            let r = j
                .next_native_mna_drive_knot_v1(&permit, &program, q, &NO)
                .unwrap();
            let after = c.snapshot().unwrap();
            assert_eq!(r.program, program.descriptor());
            assert_eq!(
                r.program.drive_owner_ids,
                [ord.owner_id(), t.owner_id(), amps.owner_id()]
            );
            assert_eq!(r.query_time_bits, q.to_bits());
            let lo = expected.2.unwrap();
            assert_eq!(
                (r.lower.index, r.lower.time_bits),
                (lo as u64, authored[lo].to_bits())
            );
            let exact = authored[lo] == q;
            assert_eq!(
                r.relation,
                if exact {
                    NativeMnaDriveNextKnotRelationV1::Exact
                } else {
                    NativeMnaDriveNextKnotRelationV1::Interior
                }
            );
            assert_eq!(
                r.next.map(|v| (v.index, v.time_bits)),
                expected.3.map(|i| (i as u64, authored[i].to_bits()))
            );
            assert_eq!(
                (r.search_visits, r.successor_read),
                (expected.0, expected.1)
            );
            let auth = 8 * u128::from(expected.0 + u64::from(expected.1) + 1);
            assert_eq!(
                (
                    r.lookup_work.authorized,
                    r.lookup_work.actions,
                    r.lookup_work.prepaid
                ),
                (auth, auth / 8, ceiling)
            );
            assert_eq!(r.lookup_work.unused as u128, ceiling - auth);
            assert_eq!(r.time_validation.authorized, 64);
            assert_eq!(r.time_validation.prepaid, 64);
            assert_eq!(after.work_spent - before.work_spent, 64 + ceiling);
            assert_eq!(after.allocator_attempts, before.allocator_attempts);
            assert_eq!(after.payload_spent, before.payload_spent);
            assert_eq!(live(&c), base);
            if let Some(v) = r.next {
                assert!(f64::from_bits(v.time_bits) > q);
            }
        }
        if n == 5 {
            for q in [-3., 5.] {
                let old = c.snapshot().unwrap();
                let e = j
                    .next_native_mna_drive_knot_v1(&permit, &program, q, &NO)
                    .unwrap_err();
                let NativeMnaDrivePwlErrorV1::Drive(error) = e else {
                    panic!("expected typed exterior")
                };
                assert_eq!(error.stage, NativeMnaDriveStageV1::NextKnot);
                assert!(
                    matches!(error.cause,NativeMnaDriveCauseV1::Input{operand:NativeMnaDriveOperandV1::TargetTime,code:NativeMnaDriveCodeV1::OutOfRange,raw_word:Some(bits),..} if bits==q.to_bits())
                );
                let actual = error.active_work.unwrap();
                let expected = oracle(&authored, q);
                assert_eq!(actual.authorized, 8 * u128::from(expected.0 + 1));
                assert_eq!(actual.prepaid, ceiling);
                assert_eq!(
                    c.snapshot().unwrap().work_spent - old.work_spent,
                    64 + ceiling
                );
                assert_eq!(live(&c), base);
            }
            let before = c.snapshot().unwrap();
            let e = j
                .next_native_mna_drive_knot_v1(&foreign, &program, 0., &NO)
                .unwrap_err();
            assert!(matches!(e, NativeMnaDrivePwlErrorV1::WrongPermitContext));
            assert_eq!(c.snapshot().unwrap(), before);
            // Old exact row borrow unchanged by next-knot query; no new owner/pin.
            let (_, old) = j
                .sample_native_mna_drive_program_v1(&program, 0., &NO)
                .unwrap();
            j.next_native_mna_drive_knot_v1(&permit, &program, 0., &NO)
                .unwrap();
            let (_, again) = j
                .sample_native_mna_drive_program_v1(&program, 0., &NO)
                .unwrap();
            assert_eq!(old, again);
            assert_eq!(live(&c), base);
            // Actual one-short finish after real uncached successor read (query root hit).
            other
                .debit_work(WORK - c.snapshot().unwrap().work_spent - 87, &NO)
                .unwrap();
            let before = c.snapshot().unwrap();
            let e = j
                .next_native_mna_drive_knot_v1(&permit, &program, 0.5, &NO)
                .unwrap_err();
            let NativeMnaDrivePwlErrorV1::Drive(error) = e else {
                panic!("expected actual paid finish rejection")
            };
            assert_eq!(error.stage, NativeMnaDriveStageV1::NextKnot);
            assert!(
                matches!(error.cause,NativeMnaDriveCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            let work = error.active_work.unwrap();
            assert_eq!((work.prepaid, work.authorized, work.unused), (23, 16, 7));
            assert_eq!(error.completed.time_validation.unwrap().authorized, 64);
            assert_eq!(c.snapshot().unwrap().work_spent - before.work_spent, 87);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                before.allocator_attempts
            );
            assert_eq!(live(&c), base);
        }
    }
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
}
#[test]
fn actual_next_knot_hit_cached_miss_uncached_final_exterior_paid_and_one_short() {
    direct(5);
}
#[test]
#[ignore = "explicit actual 100k authored knots logarithmic next-knot query, no row or owner"]
fn actual_next_knot_100k_logarithmic_no_owner() {
    direct(100_000);
}
