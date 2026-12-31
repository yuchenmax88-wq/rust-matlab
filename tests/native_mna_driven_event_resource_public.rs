//! R independent pre-code N4c1 public resource probes. No fixture uses forged tokens.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const W: u128 = 1_000_000;
fn limits(w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: w,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        pins: 128,
        reservations: 48,
        metadata_bytes: 1_000_000,
    }
}
fn policy() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 5,
            max_iterations: 5,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.,
                absolute_v: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 1,
            max_backtracks_per_direction: 0,
        },
    )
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
macro_rules! fixture {
    ($j:ident,$a:ident,$left:ident,$right:ident,$same:ident,$gi:ident,$gb:ident,$ge:ident,$interp:expr) => {
        let na = u64::MAX;
        let records = $j
            .import_u64(
                &[
                    1, 0, 2, na, na, 0, 1, 2, na, na, 4, 0, 1, na, na, 5, 0, 2, na, na, 2, 2, 1,
                    na, na,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let params = $j
            .import_f64(&[11., 1., 1., 0., 1., 0., 13.], &NO)
            .unwrap()
            .0;
        let src = $j
            .bind_native_mna_source_v1(2, &records, &params, &NO)
            .unwrap();
        let $a = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0, 4], &NO).unwrap().0;
        let times = $j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
        let values = $j.import_f64(&[2., 0., 2., 0., 2., 0.], &NO).unwrap().0;
        let ($left, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &times, &values, &NO)
            .unwrap();
        let copy = $j.import_f64(&[2., 0., 2., 0., 2., 0.], &NO).unwrap().0;
        let ($same, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &times, &copy, &NO)
            .unwrap();
        let rt = $j
            .import_f64(
                if $interp {
                    &[0., 2.][..]
                } else {
                    &[0., 1., 2.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let rv = $j
            .import_f64(
                if $interp {
                    &[2., 0., 4., 2.][..]
                } else {
                    &[3., 1., 3., 1., 3., 1.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let ($right, _) = $j
            .bind_native_mna_drive_program_v1(&$a, &ord, &rt, &rv, &NO)
            .unwrap();
        let $gi = $j.import_f64(&[2., 2., -2., 2., 0.], &NO).unwrap().0;
        let $gb = $j.import_f64(&[2., 1., -3., 1., 2.], &NO).unwrap().0;
        let $ge = $j.import_f64(&[3., 2., -3., 1., 2.], &NO).unwrap().0;
    };
}
type ES = NativeMnaInitialAcceptanceStageV1;
type EO = NativeMnaInitialAcceptanceOperandV1;
type EC = NativeMnaInitialAcceptanceCodeV1;
fn event_input(e: NativeMnaDrivenEventAcceptanceErrorV1, operand: EO, code: EC) {
    let NativeMnaDrivenEventAcceptanceErrorV1::Lower {
        error:
            NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                error,
                sample: None,
            },
    } = e
    else {
        panic!("wrong event error {e:?}")
    };
    assert_eq!(error.stage, ES::Bind);
    assert!(
        matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{operand:o,code:c,..} if o==operand&&c==code)
    );
    assert_eq!(
        error.completed,
        NativeMnaInitialAcceptanceCompletedV1::default()
    );
    assert_eq!(error.active_work, None);
}
fn exercise(interp: bool, cap: u128, expect_success: bool) -> u128 {
    let (c, mut permit) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(cap), &NO).unwrap();
    let (gm, p) = policy();
    fixture!(j, a, left, right, same, gi, gb, ge, interp);
    let (initial, _) = j
        .accept_native_mna_driven_initial_v1(permit.driven_mut(), &a, &gi, &left, 0., gm, p, &NO)
        .unwrap();
    let (previous, _) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &gb,
            &left,
            &initial,
            1.,
            gm,
            p,
            &NO,
        )
        .unwrap();
    let old = previous.descriptor();
    let base = live(&c);
    let before = j.snapshot().unwrap().work_spent;
    let bad = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &ge,
            &same,
            &right,
            &previous,
            gm,
            p,
            &NO,
        )
        .unwrap_err();
    event_input(bad, EO::PreviousState, EC::WrongSource);
    let bad = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &ge,
            &left,
            &left,
            &previous,
            gm,
            p,
            &NO,
        )
        .unwrap_err();
    event_input(bad, EO::RightProgram, EC::SameProgram);
    assert_eq!(j.snapshot().unwrap().work_spent, before);
    assert_eq!(live(&c), base);
    let context_before = c.snapshot().unwrap();
    let result = j.accept_native_mna_driven_event_v1(
        &mut permit,
        &a,
        &ge,
        &left,
        &right,
        &previous,
        gm,
        p,
        &NO,
    );
    let after = j.snapshot().unwrap().work_spent;
    assert_eq!(
        c.snapshot().unwrap().work_spent - context_before.work_spent,
        after - before
    );
    assert_eq!(previous.descriptor(), old);
    assert_eq!(previous.as_slice(), &[2., 1., -3., 1., 2.]);
    if !expect_success {
        let NativeMnaDrivenEventAcceptanceErrorV1::Lower {
            error:
                NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                    error,
                    sample: Some(_),
                },
        } = result.unwrap_err()
        else {
            panic!("expected actual final paid publication failure")
        };
        assert_eq!(error.stage, ES::Publish);
        assert!(
            matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert!(error.completed.physical.is_some());
        assert_eq!(live(&c), base);
        return after;
    }
    let (token, r) = result.unwrap();
    let q = r.acceptance.acceptance;
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(r.acceptance.program, right.descriptor());
    assert_eq!(token.descriptor().program, right.descriptor());
    assert_eq!(token.descriptor().state, q.state);
    assert_eq!(q.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(
        (
            q.state.lineage_id,
            q.state.step_index,
            q.state.predecessor_lineage_id,
            q.state.time_bits,
            q.state.h_bits
        ),
        (3, 2, Some(2), 1f64.to_bits(), None)
    );
    assert_eq!(q.state.x_owner_id, ge.owner_id());
    assert_eq!(token.as_slice(), ge.as_slice());
    assert_eq!(
        q.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    let e = q.initial_evaluation;
    assert_eq!(e.descriptor.mode, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(
        e.descriptor.history_owner_ids,
        [Some(previous.values().owner_id()), None]
    );
    assert_eq!(e.descriptor.discretization, None);
    assert_eq!(e.coefficient_work, None);
    assert_eq!(q.physical.descriptor, q.nonlinear.final_eval_descriptor);
    assert_eq!(q.physical.history_owner_ids, e.descriptor.history_owner_ids);
    assert_eq!(
        q.physical.distinct_history_bytes,
        u128::from(previous.values().capacity_bytes())
    );
    assert_eq!(q.physical.lengths, [2, 2]);
    assert_eq!(q.physical.requested_bytes, [64, 16]);
    assert_eq!(q.physical.actual_capacity_bytes, [64, 16]);
    assert_eq!(q.physical.work.authorized, 1727);
    assert_eq!(q.physical.physical.energy, None);
    let x = q.physical.physical;
    assert_eq!(
        (
            x.source_delivered_w,
            x.resistor_absorbed_w,
            x.capacitor_absorbed_w,
            x.inductor_absorbed_w
        ),
        (11., 4., 1., 6.)
    );
    assert_eq!(
        (
            x.capacitor_stored_j,
            x.inductor_stored_j,
            x.max_kcl_a,
            x.power_balance_w
        ),
        (0.5, 2., 0., 0.)
    );
    assert_eq!(q.nonlinear.counts, NativeMnaNonlinearCountsV1::default());
    assert!(q.nonlinear.initial_check.within_tolerance);
    for f in [q.time_validation, q.publication] {
        assert_eq!(
            (f.authorized, f.prepaid, f.actions, f.refills, f.unused),
            (64, 64, 1, 1, 0)
        );
    }
    let sample_cost = match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => {
            assert!(!interp);
            assert_eq!(s.descriptor.program, right.descriptor());
            assert_eq!(
                (
                    s.descriptor.target_time_bits,
                    s.descriptor.knot_index,
                    s.descriptor.row_start,
                    s.descriptor.row_len
                ),
                (1f64.to_bits(), 1, 2, 2)
            );
            s.time_validation.prepaid + s.lookup_work.prepaid
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
            assert!(interp);
            assert_eq!(s.descriptor.program, right.descriptor());
            assert_eq!(
                (
                    s.descriptor.target_time_bits,
                    s.descriptor.lower_knot_index,
                    s.descriptor.upper_knot_index
                ),
                (1f64.to_bits(), 0, 1)
            );
            assert_eq!(
                (
                    s.initialized_values,
                    s.actual_capacity_bytes,
                    s.interpolation_work.authorized
                ),
                (2, 16, 1024)
            );
            s.time_validation.prepaid + s.lookup_work.prepaid + s.interpolation_work.prepaid
        }
    };
    let nw = q.nonlinear.work;
    assert_eq!(
        nw,
        NativeMnaNonlinearWorkV1 {
            validate: nw.validate,
            initial_check: nw.initial_check,
            ..Default::default()
        }
    );
    assert_eq!(
        after - before,
        64 + sample_cost
            + e.work.prepaid
            + nw.validate
            + nw.initial_check
            + q.physical.work.prepaid
            + 64
    );
    // Same job and owner repins share the real distinct pin slot, while
    // retaining another reference to its immutable bytes.
    assert_eq!(live(&c), base);
    assert_eq!(token.values().owner_id(), ge.owner_id());
    assert!(std::ptr::eq(token.as_slice(), ge.as_slice()));
    let capacity = ge.capacity_bytes();
    drop(ge);
    assert_eq!(live(&c), base);
    assert_eq!(token.as_slice(), &[3., 2., -3., 1., 2.]);
    drop(token);
    assert_eq!(
        live(&c),
        (
            base.0 - capacity,
            base.1,
            base.2 - 1,
            base.3 - 1,
            base.4,
            base.5
        ),
    );
    eprintln!(
        "R event interpolation={interp} total={after} event={} receipt={r:?}",
        after - before
    );
    after
}
#[test]
fn n4c1_r_actual_public_event_and_publish_one_short() {
    let total = exercise(false, W, true);
    exercise(false, total - 1, false);
    exercise(true, W, true);
}
#[test]
fn n4c1_r_event_metadata_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(W));
    let q = quote_native_mna_driven_event_context_v1(req, slots()).unwrap();
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_driven_event_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_driven_event_context_v1(req,s,&NO),Err(e) if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
#[test]
fn n4c1_r_actual_signed_zero_restart_and_siblings() {
    let (c, mut permit) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(W), &NO).unwrap();
    let (mut gm, p) = policy();
    gm.restart = 2;
    let na = u64::MAX;
    let raw = j
        .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na], &NO)
        .unwrap()
        .0;
    let params = j.import_f64(&[99., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v1(1, &raw, &params, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let time = j.import_f64(&[0., 1., 2., 3.], &NO).unwrap().0;
    let lv = j.import_f64(&[2.; 4], &NO).unwrap().0;
    let rv = j.import_f64(&[3.; 4], &NO).unwrap().0;
    let rv2 = j.import_f64(&[3.; 4], &NO).unwrap().0;
    let (left, _) = j
        .bind_native_mna_drive_program_v1(&a, &ord, &time, &lv, &NO)
        .unwrap();
    let (right, _) = j
        .bind_native_mna_drive_program_v1(&a, &ord, &time, &rv, &NO)
        .unwrap();
    let (right2, _) = j
        .bind_native_mna_drive_program_v1(&a, &ord, &time, &rv2, &NO)
        .unwrap();
    let gl = j.import_f64(&[2., -2.], &NO).unwrap().0;
    let gr = j.import_f64(&[3., -3.], &NO).unwrap().0;
    let (initial, _) = j
        .accept_native_mna_driven_initial_v1(permit.driven_mut(), &a, &gl, &left, -0., gm, p, &NO)
        .unwrap();
    let (event, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &gr,
            &left,
            &right,
            &initial,
            gm,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(r.acceptance.acceptance.state.time_bits, (-0.0f64).to_bits());
    let NativeMnaDrivePwlReceiptV1::Exact(s) = r.acceptance.sample else {
        panic!()
    };
    assert_eq!(
        (s.descriptor.target_time_bits, s.descriptor.knot_time_bits),
        ((-0.0f64).to_bits(), 0)
    );
    let (sibling, _) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &gr,
            &left,
            &right,
            &initial,
            gm,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            sibling.descriptor().state.lineage_id,
            sibling.descriptor().state.predecessor_lineage_id
        ),
        (3, Some(1))
    );
    let (new_event, _) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &gr,
            &right,
            &right2,
            &event,
            gm,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            new_event.descriptor().state.lineage_id,
            new_event.descriptor().state.predecessor_lineage_id
        ),
        (4, Some(2))
    );
    let before = j.snapshot().unwrap().work_spent;
    let base = live(&c);
    let bad = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &gr,
            &right,
            &event,
            0.,
            gm,
            p,
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        bad,
        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
            error: NativeMnaInitialAcceptanceErrorV1 {
                cause: NativeMnaInitialAcceptanceCauseV1::Input {
                    code: EC::NonIncreasingTime,
                    ..
                },
                ..
            },
            sample: None
        }
    ));
    let bad = j
        .accept_native_mna_driven_be_v1(permit.driven_mut(), &a, &gl, &left, &event, 1., gm, p, &NO)
        .unwrap_err();
    assert!(matches!(
        bad,
        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
            error: NativeMnaInitialAcceptanceErrorV1 {
                stage: ES::Bind,
                cause: NativeMnaInitialAcceptanceCauseV1::Input {
                    code: EC::WrongSource,
                    ..
                },
                ..
            },
            sample: None
        }
    ));
    // Create a genuine same-program Event pair at same time (two siblings). Phase must precede h.
    let bad = j
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &a,
            &gr,
            &right,
            &event,
            &sibling,
            1.,
            gm,
            p,
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        bad,
        NativeMnaDrivenAcceptanceErrorV1::Acceptance {
            error: NativeMnaInitialAcceptanceErrorV1 {
                stage: ES::Bind,
                cause: NativeMnaInitialAcceptanceCauseV1::Input {
                    operand: EO::PreviousState,
                    code: EC::InvalidHistoryPhase,
                    ..
                },
                ..
            },
            sample: None
        }
    ));
    assert_eq!(live(&c), base);
    // NonIncreasingTime is a real ValidateTime charge; all other binds unpaid.
    assert_eq!(j.snapshot().unwrap().work_spent - before, 64);
    let (be, b) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &gr,
            &right,
            &event,
            1.,
            gm,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            b.acceptance.state.lineage_id,
            b.acceptance.state.predecessor_lineage_id,
            b.acceptance.state.h_bits
        ),
        (5, Some(2), Some(1f64.to_bits()))
    );
    let (bdf, b) = j
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &a,
            &gr,
            &right,
            &be,
            &event,
            2.,
            gm,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            bdf.descriptor().state.lineage_id,
            b.previous_lineage_id,
            b.older_lineage_id
        ),
        (6, 5, 2)
    );
    assert_eq!(
        b.acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [
            Some(be.values().owner_id()),
            Some(event.values().owner_id())
        ]
    );
    assert_eq!(bdf.as_slice(), &[3., -3.]);
    assert_eq!(initial.as_slice(), &[2., -2.]);
}
