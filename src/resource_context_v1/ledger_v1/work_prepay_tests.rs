use super::*;

fn limits(work_credits: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 1_000_000,
        work_credits,
        payload_bytes: 1_000_000,
        disk_bytes: 0,
        workers,
    }
}
fn context(work: u128, cancel: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(work, 4)),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 4,
            reservations: 4,
            pins: 4,
            metadata_bytes: 1_000_000,
        },
        cancel,
    )
    .unwrap()
}
fn assert_credit(r: WorkPrepayReceiptV1, paid: u128, used: u128, refills: u128) {
    assert_eq!(r.prepaid, paid);
    assert_eq!(r.authorized, used);
    assert_eq!(u128::from(r.unused), paid - used);
    assert!(r.unused < WORK_PREPAY_QUANTUM_V1);
    assert_eq!(r.refills, refills);
}

#[test]
fn exact_cap_partial_grant_and_zero_cost_refusal() {
    let cancel = AtomicBool::new(false);
    let ctx = context(4097, &cancel);
    let job = ctx.open_job(limits(4097, 1), &cancel).unwrap();
    let mut w = WorkPrepayV1::new(&job, &cancel);
    let e = w.charge(0).unwrap_err();
    assert_eq!(e, limit(C::InvalidRequest, D::WorkCredits, None, 1, 0));
    let e = w.charge(4097).unwrap_err();
    assert_eq!(
        e,
        limit(C::InvalidRequest, D::WorkCredits, None, 4097, 4096)
    );
    assert_eq!(ctx.snapshot().unwrap().work_spent, 0);
    for _ in 0..4097 {
        w.charge(1).unwrap();
    }
    assert_credit(w.receipt(), 4097, 4097, 2);
    assert_eq!(w.receipt().actions, 4097);
    let before = w.receipt();
    assert_eq!(
        w.charge(1).unwrap_err(),
        limit(C::WorkLimit, D::WorkCredits, Some(L::Context), 4098, 4097)
    );
    assert_eq!(w.receipt(), before);
    let r = w.seal().unwrap();
    assert_eq!(r.barriers, 1);
    assert_eq!(job.snapshot().unwrap().work_spent, 4097);
    assert_eq!(ctx.snapshot().unwrap().work_spent, 4097);
}

#[test]
fn spanning_refill_and_failure_preserves_old_balance() {
    let c = AtomicBool::new(false);
    let ctx = context(4097, &c);
    let job = ctx.open_job(limits(4097, 1), &c).unwrap();
    let mut w = WorkPrepayV1::new(&job, &c);
    w.charge(3).unwrap();
    assert_credit(w.receipt(), 4096, 3, 1);
    let before = w.receipt();
    assert_eq!(
        w.charge(4095).unwrap_err(),
        limit(C::WorkLimit, D::WorkCredits, Some(L::Context), 4098, 4097)
    );
    assert_eq!(w.receipt(), before);
    w.charge(4094).unwrap();
    assert_credit(w.receipt(), 4097, 4097, 2);
    let r = w.seal().unwrap();
    assert_eq!(r.actions, 2);
}

#[test]
fn independent_jobs_and_same_job_concurrent_finite_caps() {
    let c = AtomicBool::new(false);
    let ctx = context(8193, &c);
    let j1 = ctx.open_job(limits(4096, 1), &c).unwrap();
    let j2 = ctx.open_job(limits(8193, 1), &c).unwrap();
    let mut a = WorkPrepayV1::new(&j1, &c);
    a.charge(4096).unwrap();
    assert_eq!(
        a.charge(1).unwrap_err(),
        limit(C::WorkLimit, D::WorkCredits, Some(L::Job), 4097, 4096)
    );
    let (x, y) = std::thread::scope(|s| {
        let x = s.spawn(|| {
            let mut w = WorkPrepayV1::new(&j2, &c);
            w.charge(1).unwrap();
            w.receipt()
        });
        let y = s.spawn(|| {
            let mut w = WorkPrepayV1::new(&j2, &c);
            w.charge(1).unwrap();
            w.receipt()
        });
        (x.join().unwrap(), y.join().unwrap())
    });
    assert_eq!(x.prepaid + y.prepaid, 4097);
    assert_eq!(x.authorized + y.authorized, 2);
    assert_eq!(ctx.snapshot().unwrap().work_spent, 8193);
    assert_eq!(j2.snapshot().unwrap().work_spent, 4097);
    assert_eq!(ctx.snapshot().unwrap().live_reservations, 0);
    let mut b = WorkPrepayV1::new(&j2, &c);
    assert_eq!(b.charge(1).unwrap_err().layer, Some(L::Context));
}

#[test]
fn cancellation_retention_and_barrier_floor() {
    let c = AtomicBool::new(false);
    let ctx = context(5000, &c);
    let job = ctx.open_job(limits(5000, 1), &c).unwrap();
    let mut w = WorkPrepayV1::new(&job, &c);
    c.store(true, Ordering::Release);
    assert_eq!(w.charge(1).unwrap_err().code, C::Cancelled);
    assert_eq!(ctx.snapshot().unwrap().work_spent, 0);
    c.store(false, Ordering::Release);
    w.charge(1).unwrap();
    assert_eq!(w.additional_needed(4999), 904);
    w.barrier(4999).unwrap();
    let before = w.receipt();
    assert_eq!(
        w.barrier(5000).unwrap_err(),
        limit(C::WorkLimit, D::WorkCredits, Some(L::Context), 5001, 5000)
    );
    assert_eq!(w.receipt(), before);
    c.store(true, Ordering::Release);
    assert_eq!(w.charge(1).unwrap_err().code, C::Cancelled);
    assert_eq!(w.barrier(0).unwrap_err().code, C::Cancelled);
    assert_eq!(w.receipt(), before);
    assert_eq!(w.seal().unwrap_err().code, C::Cancelled);
    assert_eq!(job.snapshot().unwrap().work_spent, 4096);
    assert_eq!(ctx.snapshot().unwrap().work_spent, 4096);
}

#[test]
fn bounded_health_recheck_not_instantaneous_in_private_draft() {
    let c = AtomicBool::new(false);
    let ctx = context(8192, &c);
    let job = ctx.open_job(limits(8192, 1), &c).unwrap();
    let mut w = WorkPrepayV1::new(&job, &c);
    w.charge(1).unwrap();
    // A private internal fault simulation: no public health mutator.
    ctx.inner.cleanup().health = H::InvariantUnavailable;
    w.charge(4095).unwrap();
    assert_credit(w.receipt(), 4096, 4096, 1);
    assert_eq!(w.charge(1).unwrap_err().code, C::Unavailable);
    assert_eq!(w.barrier(0).unwrap_err().code, C::Unavailable);
    assert_eq!(w.receipt().barriers, 0);
    // Restore only the test-induced artificial fault before normal Drop.
    ctx.inner.cleanup().health = H::Ready;
}

#[test]
fn actual_bounded_action_loop_million_and_ten_million() {
    let c = AtomicBool::new(false);
    for n in [1_000_000_u64, 10_000_000] {
        let ctx = context(u128::from(n), &c);
        let job = ctx.open_job(limits(u128::from(n), 1), &c).unwrap();
        let mut w = WorkPrepayV1::new(&job, &c);
        let mut checksum = 0_u128;
        let start = std::time::Instant::now();
        for i in 0..n {
            w.charge(1).unwrap();
            // An actual deterministic bounded arithmetic action, performed
            // only after successful authorization, not symbolic factorization.
            checksum += u128::from(i);
        }
        let r = w.seal().unwrap();
        assert_eq!(
            std::hint::black_box(checksum),
            u128::from(n) * u128::from(n - 1) / 2
        );
        assert_credit(
            r,
            u128::from(n),
            u128::from(n),
            u128::from(n.div_ceil(4096)),
        );
        assert_eq!(r.actions, u128::from(n));
        assert_eq!(r.barriers, 1);
        assert_eq!(ctx.snapshot().unwrap().work_spent, u128::from(n));
        assert_eq!(job.snapshot().unwrap().work_spent, u128::from(n));
        println!(
            "actual_actions={n} checksum={checksum} refill_locks={} barrier_locks={} elapsed_ms={}",
            r.refills,
            r.barriers,
            start.elapsed().as_millis()
        );
    }
}

#[test]
fn private_extreme_credit_boundary_preserves_ledger_overflow_precedence() {
    let c = AtomicBool::new(false);
    let ctx = context(u128::MAX, &c);
    let job = ctx.open_job(limits(u128::MAX, 1), &c).unwrap();
    let mut w = WorkPrepayV1::new(&job, &c);
    // Private metadata boundary seam, not a claim that MAX credits were
    // actually computed. Construct consistent already-authorized counters.
    {
        let mut s = ctx.inner.cleanup();
        s.work = u128::MAX - 1;
        item_mut(&mut s.jobs, job.key).unwrap().stats.work_spent = u128::MAX - 1;
    }
    w.receipt.prepaid = u128::MAX - 1;
    w.receipt.authorized = u128::MAX - 1;
    let before = w.receipt();
    assert_eq!(
        w.charge(2).unwrap_err(),
        situated(C::Overflow, Some(D::WorkCredits), Some(L::Context))
    );
    assert_eq!(w.receipt(), before);
    assert_eq!(ctx.snapshot().unwrap().work_spent, u128::MAX - 1);
    w.charge(1).unwrap();
    assert_credit(w.receipt(), u128::MAX, u128::MAX, 1);
}
