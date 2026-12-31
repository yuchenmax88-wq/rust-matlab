//! Exact paid authored time/method validation; no simulated large trajectory.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const W: u128 = 100_000_000;
fn lim(w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 16 << 20,
        work_credits: w,
        payload_bytes: 8 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 64,
        pins: 64,
        reservations: 32,
        metadata_bytes: 1_000_000,
    }
}
fn snap(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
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
fn error<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("unexpected authored schedule"),
        Err(e) => e,
    }
}
type Code = NativeMnaDrivenScheduleCodeV1;
type Op = NativeMnaDrivenScheduleOperandV1;
type Stage = NativeMnaDrivenScheduleStageV1;
type Cause = NativeMnaDrivenScheduleCauseV1;
fn bad(times: &[f64], methods: &[u64], i: u64, op: Op, code: Code) {
    let (c, p) = create_native_mna_driven_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let t = j.import_f64(times, &NO).unwrap().0;
    let m = j.import_u64(methods, &NO).unwrap().0;
    let b = snap(&c);
    let w = j.snapshot().unwrap().work_spent;
    let e = error(j.bind_native_mna_driven_schedule_v2(&p, &t, &m, &NO));
    assert_eq!(e.stage, Stage::Scan);
    assert_eq!(e.cause, Cause::Input { operand: op, code });
    assert_eq!(e.ordinal, Some(i));
    assert_eq!(e.target_time_bits, Some(times[i as usize].to_bits()));
    assert_eq!(e.method_tag, Some(methods[i as usize]));
    assert_eq!(e.metadata_work.unwrap().authorized, 64);
    let a = e.active_work.unwrap();
    let n = times.len() as u128;
    assert_eq!(
        (a.authorized, a.prepaid, a.actions),
        (16 * (i as u128 + 1), 16 * n, i as u128 + 1)
    );
    assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + a.prepaid);
    assert_eq!(snap(&c), b);
}
#[test]
fn n5a3a_r_typed_raw_schedule_rows_and_v1_precedence() {
    bad(
        &[-1., -0., 0.],
        &[0, 1, 3],
        2,
        Op::Times,
        Code::EventTimeMismatch,
    );
    bad(
        &[0., 1., 2.],
        &[0, 1, 3],
        2,
        Op::Times,
        Code::EventTimeMismatch,
    );
    bad(
        &[0., 1., 1., 1.],
        &[0, 1, 3, 3],
        3,
        Op::Methods,
        Code::InvalidMethodPhase,
    );
    bad(
        &[0., 1., 1., 2.],
        &[0, 1, 3, 2],
        3,
        Op::Methods,
        Code::InvalidMethodPhase,
    );
    bad(&[0., 1., 1.], &[0, 1, 1], 2, Op::Times, Code::NotIncreasing);
    bad(
        &[0., 1., 2.],
        &[0, 1, 4],
        2,
        Op::Methods,
        Code::InvalidMethodTag,
    );
    let (c, p) = create_native_mna_driven_scheduled_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let t = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let b = snap(&c);
    let w = j.snapshot().unwrap().work_spent;
    let e = error(j.bind_native_mna_driven_schedule_v1(&p, &t, &m, &NO));
    assert_eq!(
        e.cause,
        Cause::Input {
            operand: Op::Times,
            code: Code::NotIncreasing
        }
    );
    assert_eq!(e.ordinal, Some(2));
    assert_eq!(e.active_work.unwrap().authorized, 48);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 112);
    assert_eq!(snap(&c), b);
    let tb = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
    let mb = j.import_u64(&[0, 1, 2], &NO).unwrap().0;
    let b = snap(&c);
    let w = j.snapshot().unwrap().work_spent;
    let (_, r) = j
        .bind_native_mna_driven_schedule_v1(&p, &tb, &mb, &NO)
        .unwrap();
    assert_eq!(r.descriptor.schema_version, 1);
    assert_eq!(r.metadata_work.authorized, 64);
    assert_eq!(r.scan_work.authorized, 48);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 112);
    assert_eq!(snap(&c), b);
}
fn large(cap: Option<u128>) -> u128 {
    let (c, p) = create_native_mna_driven_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(cap.unwrap_or(W)), &NO).unwrap();
    let mut ts = Vec::new();
    let mut ms = Vec::new();
    ts.push(-1.);
    ms.push(0);
    for k in 1..100_000 {
        ts.push(((k - 1) / 2) as f64);
        ms.push(if k % 2 == 1 { 1 } else { 3 });
    }
    let t = j.import_f64(&ts, &NO).unwrap().0;
    let m = j.import_u64(&ms, &NO).unwrap().0;
    let b = snap(&c);
    let w = j.snapshot().unwrap().work_spent;
    let r = j.bind_native_mna_driven_schedule_v2(&p, &t, &m, &NO);
    if cap.is_some() {
        let e = error(r);
        assert_eq!(e.stage, Stage::Scan);
        assert!(
            matches!(e.cause,Cause::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert_eq!(e.ordinal, Some(99_999));
        assert_eq!(e.target_time_bits, None);
        assert_eq!(e.method_tag, None);
        let a = e.active_work.unwrap();
        assert_eq!(
            (a.authorized, a.prepaid, a.actions, a.unused),
            (1_599_984, 1_599_999, 99_999, 15)
        );
        assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + 1_599_999);
    } else {
        let (plan, r) = r.unwrap();
        assert_eq!(plan.descriptor(), r.descriptor);
        assert_eq!(r.descriptor.count, 100_000);
        assert_eq!(r.descriptor.first_time_bits, (-1f64).to_bits());
        assert_eq!(r.descriptor.last_time_bits, 49_999f64.to_bits());
        assert_eq!(
            (
                r.scan_work.authorized,
                r.scan_work.prepaid,
                r.scan_work.actions,
                r.scan_work.refills,
                r.scan_work.unused
            ),
            (1_600_000, 1_600_000, 100_000, 391, 0)
        );
        assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + 1_600_000);
    }
    assert_eq!(snap(&c), b);
    w
}
#[test]
fn n5a3a_r_100k_paid_scan_last_row_one_short() {
    let w = large(None);
    large(Some(w + 64 + 1_600_000 - 1));
}
