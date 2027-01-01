//! N5b2e independent open-aware immutable roster numerical gates.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type IM = NativeMnaEvaluationMethodV1;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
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
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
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
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn ph(p: NativeMnaPhysicalReceiptV1, w: [f64; 6]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(w)
    {
        near(a, b);
    }
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
    assert!(
        p.power_balance_w.abs() <= 64. * f64::EPSILON * w[..4].iter().map(|x| x.abs()).sum::<f64>()
    );
}
type Receipt = NativeMnaDrivenOpenAcceptanceReceiptV1;
type Gauge = NativeMnaVoltageGaugeOutcomeV1;
type Rank = NativeCscRankOutcomeV1;
fn proof(r: &Receipt, d: NativeMnaDrivenAcceptedStateDescriptorV1, open: u64) {
    let p = &r.acceptance.acceptance;
    assert_eq!(r.acceptance.program, d.program);
    assert_eq!(p.state, d.state);
    let e = p.nonlinear.final_eval_descriptor;
    assert_eq!(e.source, d.state.source);
    assert_eq!(e.x_owner_id, d.state.x_owner_id);
    assert_eq!(e.mode, d.state.method);
    assert_eq!(r.gauge.descriptor, e);
    assert_eq!(p.physical.descriptor, e);
    assert_eq!(r.gauge.open_devices, open);
    assert!(matches!(r.gauge.outcome, Gauge::Referenced { .. }));
    assert!(matches!(r.rank.outcome, Rank::Proven { .. }));
    assert_eq!(r.rank.matrix, r.canonical.matrix);
    assert_eq!(r.canonical.matrix.nnz, e.numeric_nnz);
    assert_eq!(r.canonical.matrix.value_owner, e.output_owner_ids[2]);
    assert_eq!(r.previous_lineage_id, d.state.predecessor_lineage_id);
    let n = u128::from(d.state.source.unknowns);
    assert_eq!(
        r.canonical.prepaid,
        2 * (n + 1) + n + 4 * u128::from(e.numeric_nnz)
    );
    assert_eq!(p.time_validation.authorized, 64);
    assert_eq!(p.publication.authorized, 64);
    match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
        }
    }
}
fn unchanged(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.pending_bytes,
            a.committed_bytes,
            a.payload_spent
        ),
        (
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.pending_bytes,
            b.committed_bytes,
            b.payload_spent
        )
    );
}
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;
type Error = NativeMnaDrivenOpenTimedEventRosterErrorV1;
type Permit = NativeMnaDrivenOpenTimedEventRosterPermitV1;
type Cur<'r, 'a, 'j> = NativeMnaDrivenOpenTimedEventRosterCursorV1<'r, 'a, 'j>;
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
type Code = NativeMnaDrivenTimedEventRosterCodeV1;
type Cause = NativeMnaDrivenTimedEventRosterCauseV1;
fn context() -> (ResourceContextV1, Permit) {
    create_native_mna_driven_open_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap()
}
fn row<'a, 'j>(k: u64, p: &'a NativeMnaDriveProgramV1<'a, 'j>) -> Row<'a, 'j> {
    Row {
        schedule_ordinal: k,
        right_program: p,
    }
}
fn sel(
    q: NativeMnaDrivenScheduleSelectionReceiptV1,
    plan: NativeMnaDrivenScheduleDescriptorV1,
    k: u64,
    t: f64,
    tag: u64,
) {
    assert_eq!(
        (
            q.ordinal,
            q.target_time_bits,
            q.method_tag,
            q.owner_ids,
            q.work.authorized
        ),
        (k, t.to_bits(), tag, plan.owner_ids, 16)
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn check_step<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    cur: &mut Cur<'_, '_, 'j>,
    guess: &PinnedF64V1<'j>,
    k: u64,
    t: f64,
    tag: u64,
    expected: [f64; 2],
    program: NativeMnaDriveProgramDescriptorV1,
    open: u64,
    row_info: Option<(u64, u128)>,
) {
    let old = cur.current_descriptor();
    let older = cur.older_descriptor();
    let plan = cur.schedule_descriptor();
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            p,
            cur,
            Some(guess),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    let now = cur.current_descriptor();
    assert_eq!(now.program, program);
    assert_eq!(cur.active_program(), program);
    assert_eq!(now.state.lineage_id, old.state.lineage_id + 1);
    assert_eq!(now.state.step_index, k);
    assert_eq!(now.state.time_bits, t.to_bits());
    assert_eq!(cur.current_as_slice(), expected);
    assert_eq!(now.state.predecessor_lineage_id, Some(old.state.lineage_id));
    match r.outcome {
        Pull::Event {
            selection,
            acceptance,
            previous,
            retired,
        } => {
            sel(selection, plan, k, t, tag);
            assert_eq!(tag, 3);
            let q = r.selection.unwrap();
            let (idx, fee) = row_info.unwrap();
            assert_eq!(
                (
                    q.row_index,
                    q.schedule_ordinal,
                    q.work.authorized,
                    q.right_program
                ),
                (idx, k, fee, program)
            );
            assert_eq!(q.work.actions, fee / 64);
            assert_eq!(acceptance.previous_program, old.program);
            proof(&acceptance.acceptance, now, open);
            assert_eq!(previous.descriptor(), old);
            assert_eq!(previous.values().owner_id(), old.state.x_owner_id);
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(
                retired.as_ref().map(|v| v.values().owner_id()),
                older.map(|v| v.state.x_owner_id)
            );
            assert_eq!(previous.as_slice()[0], expected[0]);
            assert_eq!(cur.older_descriptor(), None);
            assert_eq!(now.state.h_bits, None);
            assert_eq!(now.state.method, IM::Event);
            let v = expected[0];
            let i = expected[1];
            let phy = acceptance
                .acceptance
                .acceptance
                .acceptance
                .physical
                .physical;
            ph(phy, [0., -i * v, i * v, 0., v * v / 2., 0.]);
            assert_eq!(phy.energy, None);
            if open > 0 {
                assert!(
                    matches!(acceptance.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(q) if q.initialized_values==1 && q.interpolation_work.authorized==512)
                );
            } else {
                assert!(
                    matches!(acceptance.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Exact(q) if q.descriptor.knot_index==1)
                );
            }
        }
        Pull::Advanced {
            selection,
            acceptance,
            retired,
        } => {
            assert!(r.selection.is_none() && row_info.is_none());
            sel(selection, plan, k, t, tag);
            proof(&acceptance, now, open);
            assert_eq!(cur.older_descriptor(), Some(old));
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(
                retired.as_ref().map(|v| v.values().owner_id()),
                older.map(|v| v.state.x_owner_id)
            );
            assert_eq!(
                now.state.method,
                if tag == 1 {
                    IM::BackwardEuler
                } else {
                    IM::Bdf2
                }
            );
            assert_eq!(
                acceptance.older_lineage_id,
                if tag == 2 {
                    older.map(|s| s.state.lineage_id)
                } else {
                    None
                }
            );
        }
        _ => panic!("actual transition"),
    }
}
#[test]
fn automatic_two_event_rc_and_single_event_bdf2() {
    // Independent exact rank-compliant RC. Two branches share the same actual
    // physical topology; one exercises two Events, the other BE+BDF2 restart.
    for two_events in [true, false] {
        let (ctx, mut permit) = context();
        let j = ctx.open_job(limits(), &NO).unwrap();
        let raw = j
            .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
            .unwrap()
            .0;
        let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v2(1, &raw, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[2], &NO).unwrap().0;
        let tl = j.import_f64(&[0., 2., 6.], &NO).unwrap().0;
        let tr = j.import_f64(&[0., 3., 6.], &NO).unwrap().0;
        let l = j.import_f64(&[1.5; 3], &NO).unwrap().0;
        let r = j.import_f64(&[-0.; 3], &NO).unwrap().0;
        let r2 = j.import_f64(&[1.5; 3], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v2(&s, &ord, &tl, &l, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &ord, &tl, &r, &NO)
            .unwrap()
            .0;
        let right2 = j
            .bind_native_mna_drive_program_v2(&s, &ord, &tr, &r2, &NO)
            .unwrap()
            .0;
        let times = if two_events {
            vec![0., 1., 1., 3., 3., 4.]
        } else {
            vec![0., 1., 1., 3., 5.]
        };
        let tags = if two_events {
            vec![0, 1, 3, 1, 3, 1]
        } else {
            vec![0, 1, 3, 1, 2]
        };
        let ts = j.import_f64(&times, &NO).unwrap().0;
        let ms = j.import_u64(&tags, &NO).unwrap().0;
        let (schedule, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(permit.timed_mut(), &ts, &ms, &NO)
            .unwrap();
        let rows = if two_events {
            vec![row(2, &right), row(4, &right2)]
        } else {
            vec![row(2, &right)]
        };
        let (roster, b) = j
            .bind_native_mna_driven_open_timed_event_roster_v1(
                &permit, &schedule, &s, &left, &rows, &NO,
            )
            .unwrap();
        assert_eq!(b.metadata.authorized, 64);
        assert_eq!(
            b.scan.authorized,
            16 * times.len() as u128 + 64 * rows.len() as u128
        );
        assert_eq!(roster.descriptor(), b.descriptor);
        let x = j.import_f64(&[1., -3.], &NO).unwrap().0;
        let (mut cur, r) = j
            .start_native_mna_driven_open_timed_event_roster_v1(
                &mut permit,
                &roster,
                &x,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        sel(r.selection, cur.schedule_descriptor(), 0, 0., 0);
        proof(&r.acceptance, cur.current_descriptor(), 0);
        assert_eq!(cur.active_program(), left.descriptor());
        let states = if two_events {
            vec![
                [0.25, -0.75],
                [0.25, -0.375],
                [0.0625, -0.09375],
                [0.0625, -0.1875],
                [0.015625, -0.046875],
            ]
        } else {
            vec![[0.25, -0.75], [0.25, -0.375], [0.0625, -0.09375], [0., 0.]]
        };
        for (i, value) in states.iter().enumerate() {
            let k = i + 1;
            let x = j.import_f64(value, &NO).unwrap().0;
            let (pr, open) = if k == 1 {
                (&left, 0)
            } else if two_events && k >= 4 {
                (&right2, 0)
            } else {
                (&right, 1)
            };
            let row_info = match (k, two_events) {
                (2, true) => Some((0, 128)),
                (2, false) => Some((0, 64)),
                (4, true) => Some((1, 64)),
                _ => None,
            };
            check_step(
                &j,
                &mut permit,
                &mut cur,
                &x,
                k as u64,
                times[k],
                tags[k],
                *value,
                pr.descriptor(),
                open,
                row_info,
            );
        }
        let before = ctx.snapshot().unwrap();
        let r = j
            .pull_native_mna_driven_open_timed_event_roster_v1(
                &mut permit,
                &mut cur,
                None,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        assert!(r.selection.is_none());
        assert!(
            matches!(r.outcome,Pull::Finished{last_step_index} if last_step_index==states.len() as u64)
        );
        assert_eq!(before.work_spent, ctx.snapshot().unwrap().work_spent);
        unchanged(before, ctx.snapshot().unwrap());
    }
}
#[test]
fn malformed_rows_actual_prefix_and_equal_value_distinct_owners() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let raw = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let t = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let a = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let b = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let c = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &t, &a, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &b, &NO)
        .unwrap()
        .0;
    let c = j
        .bind_native_mna_drive_program_v2(&s, &o, &t, &c, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1., 1., 2., 2., 3.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1, 3, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(permit.timed_mut(), &t, &m, &NO)
        .unwrap();
    for (rows, code, ord, idx, actual, fee, counts) in [
        (vec![], Code::MissingRow, Some(2), Some(0), None, 48, (2, 0)),
        (
            vec![row(3, &b)],
            Code::MisalignedRow,
            Some(2),
            Some(0),
            Some(3),
            112,
            (2, 0),
        ),
        (
            vec![row(2, &a)],
            Code::SameProgram,
            Some(2),
            Some(0),
            Some(2),
            112,
            (2, 0),
        ),
        (
            vec![row(2, &b), row(2, &c)],
            Code::MisalignedRow,
            Some(4),
            Some(1),
            Some(2),
            208,
            (4, 1),
        ),
        (
            vec![row(2, &b), row(4, &c), row(5, &a)],
            Code::ExtraRow,
            None,
            Some(2),
            None,
            224,
            (6, 2),
        ),
    ] {
        let e = j
            .bind_native_mna_driven_open_timed_event_roster_v1(
                &permit, &schedule, &s, &a, &rows, &NO,
            )
            .err()
            .unwrap();
        assert_eq!(e.cause, Cause::Input { code });
        assert_eq!(
            (e.schedule_ordinal, e.row_index, e.actual_row_ordinal),
            (ord, idx, actual)
        );
        assert_eq!((e.schedule_rows_validated, e.roster_rows_validated), counts);
        assert_eq!(e.metadata.unwrap().authorized, 64);
        assert_eq!(e.active_work.unwrap().authorized, fee);
    }
    let rows = [row(2, &b), row(4, &c)];
    let (roster, _) = j
        .bind_native_mna_driven_open_timed_event_roster_v1(&permit, &schedule, &s, &a, &rows, &NO)
        .unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (mut cur, _) = j
        .start_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &roster,
            &x,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(1),
            policy(),
            &NO
        )
        .unwrap()
        .outcome,
        Pull::Advanced { .. }
    ));
    let active = cur.current_descriptor();
    let older = cur.older_descriptor();
    let r = j.pull_native_mna_driven_open_timed_event_roster_v1(
        &mut permit,
        &mut cur,
        None,
        gm(1),
        policy(),
        &AtomicBool::new(true),
    );
    assert!(r.is_err());
    assert_eq!(cur.current_descriptor(), active);
    assert_eq!(cur.older_descriptor(), older);
    assert_eq!(cur.active_program(), a.descriptor());
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(r.selection.unwrap().right_program, b.descriptor());
    assert!(matches!(r.outcome, Pull::Event { .. }));
    assert_eq!(cur.active_program(), b.descriptor());
    assert_eq!(cur.current_descriptor().state.lineage_id, 3);
}

#[test]
fn immutable_event_failure_genuine_floating_and_nonsingular_unproven() {
    for floating in [true, false] {
        let (ctx, mut permit) = context();
        let j = ctx.open_job(limits(), &NO).unwrap();
        let (n, raw, p, ord) = if floating {
            (1, vec![10, 0, 1, X, X], vec![1.], vec![0])
        } else {
            (
                2,
                vec![
                    10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2, 10, 0, 2, X, X,
                    10, 1, 2, X, X,
                ],
                vec![1., 1., 2., 1., 2., 2.],
                vec![4, 5],
            )
        };
        let raw = j.import_u64(&raw, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v2(n, &raw, &p, &NO).unwrap();
        let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&ord, &NO).unwrap().0;
        let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
        let l = j.import_f64(&vec![2.; 2 * ord.len()], &NO).unwrap().0;
        let r = j.import_f64(&vec![0.; 2 * ord.len()], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v2(&s, &o, &t, &l, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&s, &o, &t, &r, &NO)
            .unwrap()
            .0;
        let t = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
        let m = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
        let (schedule, _) = j
            .bind_native_mna_driven_open_timed_schedule_v1(permit.timed_mut(), &t, &m, &NO)
            .unwrap();
        let rows = [row(2, &right)];
        let (roster, _) = j
            .bind_native_mna_driven_open_timed_event_roster_v1(
                &permit, &schedule, &s, &left, &rows, &NO,
            )
            .unwrap();
        let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
        let (mut cur, _) = j
            .start_native_mna_driven_open_timed_event_roster_v1(
                &mut permit,
                &roster,
                &x,
                gm(n),
                policy(),
                &NO,
            )
            .unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_roster_v1(
                &mut permit,
                &mut cur,
                None,
                gm(n),
                policy(),
                &NO
            )
            .unwrap()
            .outcome,
            Pull::Advanced { .. }
        ));
        let active = cur.current_descriptor();
        let older = cur.older_descriptor();
        for _ in 0..2 {
            let before = ctx.snapshot().unwrap();
            let Error::Timed {
                selection: Some(row),
                error: NativeMnaDrivenOpenTimedEventErrorV1::Event { selection, error },
            } = j
                .pull_native_mna_driven_open_timed_event_roster_v1(
                    &mut permit,
                    &mut cur,
                    None,
                    gm(n),
                    policy(),
                    &NO,
                )
                .unwrap_err()
            else {
                panic!("actual selected Event refusal")
            };
            assert_eq!(
                (
                    row.row_index,
                    row.schedule_ordinal,
                    row.work.authorized,
                    row.right_program
                ),
                (0, 2, 64, right.descriptor())
            );
            assert_eq!(selection.ordinal, 2);
            if floating {
                assert!(matches!(
                    error.cause,
                    NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic {
                        cause: NativeMnaOpenDiagnosticCauseV1::Floating,
                        ..
                    }
                ));
                assert!(matches!(
                    error.diagnostics.gauge.unwrap().outcome,
                    Gauge::Floating { .. }
                ));
                assert!(error.diagnostics.rank.is_none());
            } else {
                assert!(matches!(
                    error.cause,
                    NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic {
                        cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                        ..
                    }
                ));
                assert!(matches!(
                    error.diagnostics.gauge.unwrap().outcome,
                    Gauge::Referenced { .. }
                ));
                let rank = error.diagnostics.rank.unwrap();
                assert_eq!(error.diagnostics.canonical.unwrap().matrix, rank.matrix);
                assert!(matches!(
                    rank.outcome,
                    Rank::Unproven {
                        code: NativeCscRankUnprovenCodeV1::NotWeaklyDominant,
                        ..
                    }
                ));
            }
            unchanged(before, ctx.snapshot().unwrap());
            assert_eq!(cur.current_descriptor(), active);
            assert_eq!(cur.older_descriptor(), older);
            assert_eq!(cur.active_program(), left.descriptor());
        }
    }
}

#[test]
#[ignore = "actual 100k connected physical roster"]
fn connected_100k_automatic_open_event_restart() {
    const N: u64 = 100_000;
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut t = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    for k in 0..N {
        t.extend([10, k, k + 1, X, X, 10, k, N, X, X]);
        p.extend([1., 1.]);
        ord.push(2 * k + 1);
    }
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let t = j.import_f64(&[0., 3.], &NO).unwrap().0;
    let l = j.import_f64(&vec![1.; 2 * N as usize], &NO).unwrap().0;
    let r = j.import_f64(&vec![-0.; 2 * N as usize], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &t, &l, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &r, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1., 1., 2.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(permit.timed_mut(), &t, &m, &NO)
        .unwrap();
    let rows = [row(2, &right)];
    let (roster, b) = j
        .bind_native_mna_driven_open_timed_event_roster_v1(
            &permit, &schedule, &s, &left, &rows, &NO,
        )
        .unwrap();
    assert_eq!(b.scan.authorized, 128);
    let x = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let (mut cur, r) = j
        .start_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &roster,
            &x,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    proof(&r.acceptance, cur.current_descriptor(), 0);
    let initial = cur.current_descriptor();
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(r.selection.is_none());
    let Pull::Advanced {
        acceptance: r,
        retired: None,
        ..
    } = r.outcome
    else {
        panic!("actual BE")
    };
    proof(&r, cur.current_descriptor(), 0);
    let be = cur.current_descriptor();
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(r.selection.unwrap().right_program, right.descriptor());
    let Pull::Event {
        acceptance: r,
        previous,
        retired: Some(retired),
        ..
    } = r.outcome
    else {
        panic!("actual Event")
    };
    assert_eq!(previous.descriptor(), be);
    assert_eq!(retired.descriptor(), initial);
    drop(previous);
    drop(retired);
    proof(&r.acceptance, cur.current_descriptor(), N);
    assert_eq!(r.acceptance.canonical.matrix.nnz, 3 * N - 2);
    assert_eq!(r.acceptance.rank.reached_rows, N);
    assert_eq!(r.acceptance.rank.strict_rows, 1);
    assert!(
        matches!(r.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(q) if q.initialized_values==N && q.interpolation_work.authorized==512*u128::from(N))
    );
    assert_eq!(cur.active_program(), right.descriptor());
    assert!(cur.older_descriptor().is_none());
    let event = cur.current_descriptor();
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(r.selection.is_none());
    let Pull::Advanced {
        acceptance: r,
        retired: None,
        ..
    } = r.outcome
    else {
        panic!("restart")
    };
    proof(&r, cur.current_descriptor(), N);
    assert_eq!(cur.older_descriptor(), Some(event));
    assert_eq!(cur.current_descriptor().state.lineage_id, 4);
    assert!(cur.current_as_slice().iter().all(|v| *v == 0.));
    let r = j
        .pull_native_mna_driven_open_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(r.selection.is_none() && matches!(r.outcome, Pull::Finished { last_step_index: 3 }));
}
