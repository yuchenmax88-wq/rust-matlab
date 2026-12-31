//! Actual controller cancel boundaries and private accepted N3a cleanup.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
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

#[test]
fn n3b_cancel_private_advance_preserves_both_genuine_prior_tokens() {
    use NativeMnaAdaptiveBeControllerCodeV1 as Code;
    use NativeMnaAdaptiveBeControllerOutcomeV1 as Out;
    use NativeMnaAdaptiveBeControllerStageV1 as S;
    use NativeMnaAdaptiveBeControllerStatusV1 as Status;
    let flag = Arc::new(AtomicBool::new(false));
    let no = AtomicBool::new(false);
    let l = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (c, mut permit) = create_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 128,
            reservations: 64,
            pins: 256,
            metadata_bytes: 2_000_000,
        },
        &no,
    )
    .unwrap();
    let j = c.open_job(l, &no).unwrap();
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1., 1., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &no).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let ord = j.import_u64(&[0], &no).unwrap().0;
        let times = j.import_f64(&[0., 1.], &no).unwrap().0;
        let table = j.import_f64(&[1., 5.], &no).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &no)
            .unwrap();
        let guess = j.import_f64(&[1., -2., 1.], &no).unwrap().0;
        let gm = GmresPolicyV1 {
            restart: 3,
            max_iterations: 12,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let nonlinear = NativeMnaNonlinearPolicyV1 {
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
        };
        let p = NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h: 0.125,
            initial_h: 1.,
            maximum_h: 1.,
            end_time: 1.,
            max_total_attempts: 8,
            max_consecutive_rejections: 4,
            gmres: gm,
            nonlinear,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 0.125,
                absolute_a: 0.5,
                relative: 0.,
            },
        };
        let (initial, _) = j
            .accept_native_mna_driven_initial_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                &guess,
                &program,
                0.,
                gm,
                nonlinear,
                &no,
            )
            .unwrap();
        let (mut cursor, _) = j
            .begin_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                initial,
                p,
                &no,
            )
            .unwrap();
        let first = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &no,
            )
            .unwrap();
        assert_eq!(first.outcome, Some(Out::Rejected));
        let second = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &no,
            )
            .unwrap();
        assert_eq!(second.outcome, Some(Out::Accepted));
        let current = cursor.current().descriptor();
        let older = cursor.older().unwrap().descriptor();
        assert_eq!((current.state.lineage_id, older.state.lineage_id), (7, 6));
        let prior_current = cursor.current().as_slice().to_vec();
        let prior_older = cursor.older().unwrap().as_slice().to_vec(); // test-only snapshots, not engine allocation
        let base = live(&c);
        let old = c.snapshot().unwrap();
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        TEST_PROBE.with(|probe| {
            assert!(probe.borrow().is_none());
            *probe.borrow_mut() = Some(Box::new(move |point| {
                if let TestPoint::MnaAdaptiveBeControllerAfterSeal {
                    stage: S::Decision,
                    work,
                    ..
                } = point
                {
                    assert_eq!(work.authorized, 64);
                    sh.set(true);
                    f.store(true, Ordering::SeqCst);
                }
            }));
        });
        let e = j
            .advance_native_mna_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &flag,
            )
            .unwrap_err();
        TEST_PROBE.with(|probe| *probe.borrow_mut() = None);
        assert!(seen.get());
        assert_eq!(e.stage, S::Decision);
        assert_eq!(
            e.completed.knot.unwrap().next.unwrap().time_bits,
            1f64.to_bits()
        );
        assert_eq!(e.completed.cap_time_bits, Some(1f64.to_bits()));
        assert!(
            matches!(e.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        assert_eq!(cursor.status(), Status::Stopped(Code::DecisionFailure));
        assert_eq!(cursor.current().descriptor(), current);
        assert_eq!(cursor.older().unwrap().descriptor(), older);
        assert_eq!(cursor.current().as_slice(), prior_current);
        assert_eq!(cursor.older().unwrap().as_slice(), prior_older);
        assert_eq!(live(&c), base);
        assert!(c.snapshot().unwrap().work_spent > old.work_spent);
        let ctr = cursor.counters();
        assert_eq!(
            (ctr.issued, ctr.completed, ctr.accepted, ctr.rejected),
            (3, 3, 1, 1)
        );
        assert_eq!(e.completed.counters, ctr);
        let private = e.completed.trial.unwrap();
        assert_eq!(private.publication.unwrap().authorized, 64);
        assert_eq!(
            (
                private.steps[0].unwrap().lineage_id,
                private.steps[1].unwrap().lineage_id,
                private.steps[2].unwrap().lineage_id
            ),
            (8, 9, 10)
        );
        assert!(e.completed.decision.is_none());
        let (previous, prior) = cursor.into_states();
        assert_eq!(previous.descriptor(), current);
        assert_eq!(prior.as_ref().unwrap().descriptor(), older);
        assert_eq!(live(&c), base);
        let (next, r) = j
            .accept_native_mna_driven_be_v1(
                permit.adaptive_mut().driven_mut(),
                &shape,
                previous.values(),
                &program,
                &previous,
                1.,
                gm,
                nonlinear,
                &no,
            )
            .unwrap();
        assert_eq!(r.acceptance.state.lineage_id, 11);
        assert_eq!(r.acceptance.state.predecessor_lineage_id, Some(7));
        drop(next);
        assert_eq!(live(&c), base);
        drop(previous);
        drop(prior);
    }
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
}
