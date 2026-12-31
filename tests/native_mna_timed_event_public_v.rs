//! N5a3a independent pre-code exact authored timed Event/BE/BDF2.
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
const TIMES: [f64; 7] = [0., 1., 1., 2., 2., 3., 4.];
const TAGS: [u64; 7] = [0, 1, 3, 1, 3, 1, 2];
const Y: [f64; 7] = [1., 1., 1., 2., 2., 11. / 8., 1.];
const Z: [f64; 7] = [0., 0., 1.5, 1., -1.25, -5. / 8., -0.25];
const SOURCE: [f64; 7] = [2., 2., 2., 4., 1.5, 33. / 32., 0.75];
const PASSIVE: [f64; 7] = [2., 2., 0.5, 2., 4., 121. / 64., 1.];
fn vector(rl: bool, k: usize) -> Vec<f64> {
    if rl {
        let v = if k < 4 { 2. } else { 0.75 };
        vec![v, Z[k], -Y[k], Y[k]]
    } else {
        vec![Y[k], Z[k]]
    }
}
fn expected(rl: bool, k: usize) -> [f64; 6] {
    let stored = Y[k] * Y[k] / 2.;
    let power = Y[k] * Z[k];
    if rl {
        [SOURCE[k], PASSIVE[k], 0., power, 0., stored]
    } else {
        [SOURCE[k], PASSIVE[k], power, 0., stored, 0.]
    }
}
fn energy(rl: bool, k: usize, p: NativeMnaPhysicalReceiptV1) {
    ph(p, expected(rl, k));
    if TAGS[k] == 3 || TAGS[k] == 0 {
        assert_eq!(p.energy, None);
        return;
    }
    if TAGS[k] == 1 {
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
            panic!("actual BE energy")
        };
        assert_eq!(
            (e.source_work_j, e.resistor_work_j),
            (SOURCE[k], PASSIVE[k])
        );
        let change = (Y[k] * Y[k] - Y[k - 1] * Y[k - 1]) / 2.;
        let damping = (Y[k] - Y[k - 1]).powi(2) / 2.;
        assert_eq!(
            (
                e.capacitor_change_j,
                e.inductor_change_j,
                e.capacitor_be_damping_j,
                e.inductor_be_damping_j
            ),
            if rl {
                (0., change, 0., damping)
            } else {
                (change, 0., damping, 0.)
            }
        );
    } else {
        let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = p.energy else {
            panic!("actual BDF2 energy")
        };
        assert_eq!((e.source_work_j, e.resistor_work_j), (0.75, 1.));
        assert_eq!(
            (
                e.capacitor_change_j,
                e.inductor_change_j,
                e.capacitor_discrete_defect_j,
                e.inductor_discrete_defect_j
            ),
            if rl {
                (0., -57. / 128., 0., 25. / 128.)
            } else {
                (-57. / 128., 0., 25. / 128., 0.)
            }
        );
    }
}
fn source_setup(rl: bool) -> (Vec<u64>, Vec<f64>, Vec<u64>, u64) {
    if rl {
        (
            vec![1, 0, 2, X, X, 10, 0, 1, X, X, 5, 1, 2, X, X],
            vec![9., 4., 1., 1.],
            vec![0, 1],
            2,
        )
    } else {
        (
            vec![10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X],
            vec![4., 1., 1., 9.],
            vec![0, 2],
            1,
        )
    }
}
fn table(rl: bool, k: usize) -> [f64; 4] {
    let (v, g) = match k {
        0 => (2., if rl { 0.5 } else { 2. }),
        1 => (2., if rl { 2. } else { 0.5 }),
        _ => (0.75, 1.),
    };
    if rl { [v, g, v, g] } else { [g, v, g, v] }
}
fn selection(
    q: NativeMnaDrivenScheduleSelectionReceiptV1,
    k: usize,
    owners: [ResourceOwnerIdV1; 2],
) {
    assert_eq!(
        (
            q.ordinal,
            q.method_tag,
            q.target_time_bits,
            q.work.authorized,
            q.owner_ids
        ),
        (k as u64, TAGS[k], TIMES[k].to_bits(), 16, owners)
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn pull_check<'j>(
    j: &'j JobBudgetV1,
    permit: &mut NativeMnaDrivenTimedEventPermitV1,
    cur: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
    guess: &PinnedF64V1<'j>,
    rl: bool,
    k: usize,
    owners: [ResourceOwnerIdV1; 2],
) {
    let previous = cur.current_descriptor();
    let older = cur.older_descriptor();
    let previous_values = cur.current_as_slice().to_vec();
    let previous_owner = cur.current_values().owner_id();
    let older_owner = cur.older_values().map(PinnedF64V1::owner_id);
    let n = guess.as_slice().len() as u64;
    let result = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            permit,
            cur,
            s,
            old,
            right,
            Some(guess),
            gm(n),
            policy(),
            &NO,
        )
        .unwrap();
    let now = cur.current_descriptor();
    assert_eq!(now.state.step_index, k as u64);
    assert_eq!(now.state.lineage_id, previous.state.lineage_id + 1);
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(previous.state.lineage_id)
    );
    assert_eq!(now.state.time_bits, TIMES[k].to_bits());
    assert_eq!(cur.current_as_slice(), vector(rl, k));
    assert_eq!(now.state.x_owner_id, cur.current_values().owner_id());
    match result {
        NativeMnaDrivenTimedEventPullV1::Event {
            selection: q,
            acceptance,
            previous: retained,
            retired,
        } => {
            assert_eq!(TAGS[k], 3);
            selection(q, k, owners);
            assert_eq!(retained.descriptor(), previous);
            assert_eq!(retained.as_slice(), previous_values);
            assert_eq!(retained.values().owner_id(), previous_owner);
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(retired.as_ref().map(|x| x.values().owner_id()), older_owner);
            assert_eq!(cur.older_descriptor(), None);
            assert!(cur.older_values().is_none());
            assert_eq!(now.state.time_bits, previous.state.time_bits);
            assert_eq!(now.state.method, IM::Event);
            assert_eq!(now.state.h_bits, None);
            assert_eq!(now.program, right.unwrap().descriptor());
            assert_eq!(acceptance.previous_program, old.descriptor());
            assert_eq!(acceptance.acceptance.acceptance.state, now.state);
            assert_eq!(
                acceptance.acceptance.acceptance.physical.history_owner_ids,
                [Some(previous_owner), None]
            );
            assert_eq!(
                acceptance
                    .acceptance
                    .acceptance
                    .initial_evaluation
                    .coefficient_work,
                None
            );
            assert_eq!(
                cur.current_as_slice()[if rl { 3 } else { 0 }],
                retained.as_slice()[if rl { 3 } else { 0 }]
            );
            energy(rl, k, acceptance.acceptance.acceptance.physical.physical);
            drop(retained);
            drop(retired);
        }
        NativeMnaDrivenTimedEventPullV1::Advanced {
            selection: q,
            advance,
        } => {
            assert_ne!(TAGS[k], 3);
            selection(q, k, owners);
            assert_eq!(now.program, old.descriptor());
            assert_eq!(now.state.h_bits, Some(1_f64.to_bits()));
            assert_eq!(cur.older_descriptor(), Some(previous));
            assert_eq!(cur.older_values().unwrap().owner_id(), previous_owner);
            assert_eq!(
                advance
                    .retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(
                advance.retired.as_ref().map(|x| x.values().owner_id()),
                older_owner
            );
            match advance.receipt {
                NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => {
                    assert_eq!(TAGS[k], 1);
                    assert_eq!(now.state.method, IM::BackwardEuler);
                    assert_eq!(r.acceptance.state, now.state);
                    assert_eq!(
                        r.acceptance.physical.history_owner_ids,
                        [Some(previous_owner), None]
                    );
                    energy(rl, k, r.acceptance.physical.physical);
                }
                NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                    assert_eq!(TAGS[k], 2);
                    assert_eq!(now.state.method, IM::Bdf2);
                    assert_eq!(r.acceptance.acceptance.state, now.state);
                    assert_eq!(
                        r.acceptance.acceptance.physical.history_owner_ids,
                        [Some(previous_owner), older_owner]
                    );
                    assert_eq!(
                        (r.previous_lineage_id, r.older_lineage_id),
                        (previous.state.lineage_id, older.unwrap().state.lineage_id)
                    );
                    energy(rl, k, r.acceptance.acceptance.physical.physical);
                }
            }
            drop(advance.retired);
        }
        _ => panic!("not terminal yet"),
    }
}
#[inline(never)]
fn finished<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    c: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    last: u64,
) {
    let d = c.current_descriptor();
    let older = c.older_descriptor();
    let before = j.snapshot().unwrap();
    for _ in 0..2 {
        let f = j
            .pull_native_mna_driven_timed_event_trajectory_v1(
                p,
                c,
                s,
                pr,
                None,
                None,
                gm(4),
                policy(),
                &NO,
            )
            .unwrap();
        assert!(
            matches!(f,NativeMnaDrivenTimedEventPullV1::Finished{last_step_index} if last_step_index==last)
        );
        assert_eq!(j.snapshot().unwrap().work_spent, before.work_spent);
        assert_eq!(c.current_descriptor(), d);
        assert_eq!(c.older_descriptor(), older);
    }
    let err = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            c,
            s,
            pr,
            Some(pr),
            None,
            gm(4),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        err,
        NativeMnaDrivenTimedEventErrorV1::Input {
            selection: None,
            code: NativeMnaDrivenTimedEventInputCodeV1::UnexpectedRightProgram
        }
    ));
    assert_eq!(j.snapshot().unwrap().work_spent, before.work_spent);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn missing_or_unexpected<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    c: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    right: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
    k: usize,
    owners: [ResourceOwnerIdV1; 2],
) {
    let d = c.current_descriptor();
    let older = c.older_descriptor();
    let err = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            c,
            s,
            pr,
            right,
            None,
            gm(4),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenTimedEventErrorV1::Input {
        selection: Some(q),
        code,
    } = err
    else {
        panic!("actual paid input refusal")
    };
    assert_eq!(
        code,
        if right.is_none() {
            NativeMnaDrivenTimedEventInputCodeV1::MissingRightProgram
        } else {
            NativeMnaDrivenTimedEventInputCodeV1::UnexpectedRightProgram
        }
    );
    selection(q, k, owners);
    assert_eq!(c.current_descriptor(), d);
    assert_eq!(c.older_descriptor(), older);
}
#[inline(never)]
fn wrong_active<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    c: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    wrong: &NativeMnaDriveProgramV1<'_, 'j>,
) {
    let before = j.snapshot().unwrap();
    let d = c.current_descriptor();
    let older = c.older_descriptor();
    let e = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            c,
            s,
            wrong,
            None,
            None,
            gm(4),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenTimedEventErrorV1::Program { error } = e else {
        panic!("wrong active authority")
    };
    assert_eq!(error.stage, NativeMnaDriveStageV1::Bind);
    assert!(matches!(
        error.cause,
        NativeMnaDriveCauseV1::Input {
            operand: NativeMnaDriveOperandV1::Program,
            code: NativeMnaDriveCodeV1::WrongSource,
            ..
        }
    ));
    assert_eq!(j.snapshot().unwrap().work_spent, before.work_spent);
    assert_eq!(c.current_descriptor(), d);
    assert_eq!(c.older_descriptor(), older);
}
#[inline(never)]
fn same_right<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    c: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    k: usize,
    owners: [ResourceOwnerIdV1; 2],
) {
    let before = c.current_descriptor();
    let older = c.older_descriptor();
    let e = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            c,
            s,
            pr,
            Some(pr),
            None,
            gm(4),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenTimedEventErrorV1::Event {
        selection: q,
        error:
            NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. },
            },
    } = e
    else {
        panic!("actual lower same generation rejection")
    };
    selection(q, k, owners);
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::RightProgram,
            code: NativeMnaInitialAcceptanceCodeV1::SameProgram,
            ..
        }
    ));
    assert_eq!(c.current_descriptor(), before);
    assert_eq!(c.older_descriptor(), older);
}
#[inline(never)]
fn run(rl: bool, count: usize, pulls: usize) {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let (raw, pars, ords, nodes) = source_setup(rl);
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(nodes, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ords, &NO).unwrap().0;
    let tm = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let va = j.import_f64(&table(rl, 0), &NO).unwrap().0;
    let vb = j.import_f64(&table(rl, 1), &NO).unwrap().0;
    let vc = j.import_f64(&table(rl, 2), &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vb, &NO)
        .unwrap()
        .0;
    let c = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vc, &NO)
        .unwrap()
        .0;
    let mut ts = TIMES[..count.min(7)].to_vec();
    let mut tags = TAGS[..count.min(7)].to_vec();
    for k in 7..count {
        ts.push((k - 2) as f64);
        tags.push(1);
    }
    let ts = j.import_f64(&ts, &NO).unwrap().0;
    let tags = j.import_u64(&tags, &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let (plan, r) = j
        .bind_native_mna_driven_schedule_v2(&permit, &ts, &tags, &NO)
        .unwrap();
    assert_eq!(r.descriptor, plan.descriptor());
    assert_eq!(r.descriptor.schema_version, 2);
    assert_eq!(r.descriptor.count, count as u64);
    assert_eq!(r.metadata_work.authorized, 64);
    assert_eq!(r.scan_work.authorized, 16 * count as u128);
    assert_eq!(r.descriptor.owner_ids, [ts.owner_id(), tags.owner_id()]);
    assert_eq!(
        r.descriptor.last_time_bits,
        ts.as_slice()[count - 1].to_bits()
    );
    assert_eq!(
        ctx.snapshot().unwrap().work_spent - before.work_spent,
        64 + 16 * count as u128
    );
    assert_eq!(ctx.snapshot().unwrap().live_owners, before.live_owners);
    let owners = r.descriptor.owner_ids;
    let g = j.import_f64(&vector(rl, 0), &NO).unwrap().0;
    let (mut cur, init) = j
        .start_native_mna_driven_timed_event_trajectory_v1(
            &mut permit,
            &plan,
            &s,
            &g,
            &a,
            gm(g.as_slice().len() as u64),
            policy(),
            &NO,
        )
        .unwrap();
    selection(init.selection, 0, owners);
    assert_eq!(
        cur.current_descriptor().state,
        init.acceptance.acceptance.state
    );
    assert_eq!(cur.current_descriptor().program, a.descriptor());
    assert_eq!(cur.current_as_slice(), vector(rl, 0));
    assert_eq!(cur.older_descriptor(), None);
    energy(rl, 0, init.acceptance.acceptance.physical.physical);
    drop(g);
    let mut active = &a;
    for k in 1..=pulls {
        let next = if k == 2 {
            Some(&b)
        } else if k == 4 {
            Some(&c)
        } else {
            None
        };
        if k == 1 {
            missing_or_unexpected(&j, &mut permit, &mut cur, &s, active, Some(&b), k, owners);
        }
        if k == 2 {
            missing_or_unexpected(&j, &mut permit, &mut cur, &s, active, None, k, owners);
            same_right(&j, &mut permit, &mut cur, &s, active, k, owners);
            wrong_active(&j, &mut permit, &mut cur, &s, &b);
        }
        let guess = j.import_f64(&vector(rl, k), &NO).unwrap().0;
        pull_check(
            &j,
            &mut permit,
            &mut cur,
            &s,
            active,
            next,
            &guess,
            rl,
            k,
            owners,
        );
        if let Some(next) = next {
            active = next;
        }
        drop(guess);
    }
    if count == pulls + 1 {
        finished(&j, &mut permit, &mut cur, &s, active, pulls as u64);
    } else {
        assert_eq!(cur.current_descriptor().state.step_index, pulls as u64);
        assert_eq!(cur.schedule_descriptor().count, count as u64);
        assert_eq!(
            cur.current_descriptor().state.time_bits,
            TIMES[pulls].to_bits()
        );
        assert!(cur.current_descriptor().state.step_index + 1 < count as u64);
    }
}
#[test]
fn actual_timed_rc_two_events() {
    run(false, 7, 6);
}
#[test]
fn actual_timed_rl_two_events() {
    run(true, 7, 6);
}
#[test]
fn actual_timed_terminal_event_and_initial_only() {
    run(false, 5, 4);
    run(false, 1, 0);
}
#[test]
#[ignore = "actual all 100k authored rows, only first four physical transitions"]
fn authored_100k_rows_first_two_events() {
    run(false, 100_000, 4);
}
#[test]
fn malformed_timed_raw_rows_and_old_precedence() {
    let l = limits();
    let (ctx, permit) = create_native_mna_driven_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    use NativeMnaDrivenScheduleCodeV1 as C;
    use NativeMnaDrivenScheduleOperandV1 as O;
    type InvalidRow<'a> = (&'a [f64], &'a [u64], usize, O, C);
    let invalid: [InvalidRow<'_>; 11] = [
        (&[0., 1.], &[0, 4], 1, O::Methods, C::InvalidMethodTag),
        (&[0., 1.], &[0, 3], 1, O::Methods, C::InvalidMethodPhase),
        (&[0., 1.], &[0, 2], 1, O::Methods, C::InvalidMethodPhase),
        (
            &[0., 1., 2.],
            &[0, 1, 0],
            2,
            O::Methods,
            C::InvalidMethodPhase,
        ),
        (
            &[0., 1., 1., 1.],
            &[0, 1, 3, 3],
            3,
            O::Methods,
            C::InvalidMethodPhase,
        ),
        (
            &[0., 1., 1., 2.],
            &[0, 1, 3, 2],
            3,
            O::Methods,
            C::InvalidMethodPhase,
        ),
        (&[0., 1., 2.], &[0, 1, 3], 2, O::Times, C::EventTimeMismatch),
        (
            &[0., 1., 0.5],
            &[0, 1, 3],
            2,
            O::Times,
            C::EventTimeMismatch,
        ),
        (
            &[-1., -0., 0.],
            &[0, 1, 3],
            2,
            O::Times,
            C::EventTimeMismatch,
        ),
        (&[0., 1., 1.], &[0, 1, 1], 2, O::Times, C::NotIncreasing),
        (&[0., 1., 0.5], &[0, 1, 1], 2, O::Times, C::NotIncreasing),
    ];
    for (ts, tags, k, o, c) in invalid {
        let t = j.import_f64(ts, &NO).unwrap().0;
        let m = j.import_u64(tags, &NO).unwrap().0;
        let e = j
            .bind_native_mna_driven_schedule_v2(&permit, &t, &m, &NO)
            .unwrap_err();
        assert_eq!(
            e.cause,
            NativeMnaDrivenScheduleCauseV1::Input {
                operand: o,
                code: c
            }
        );
        assert_eq!(e.ordinal, Some(k as u64));
        assert_eq!(e.target_time_bits, Some(ts[k].to_bits()));
        assert_eq!(e.method_tag, Some(tags[k]));
        assert_eq!(e.metadata_work.unwrap().authorized, 64);
        assert_eq!(e.active_work.unwrap().authorized, 16 * (k as u128 + 1));
    }
    let t = j
        .import_f64(&[0., 0.002, 0.002, 0.004, 0.004], &NO)
        .unwrap()
        .0;
    let m = j.import_u64(&[0, 1, 3, 1, 3], &NO).unwrap().0;
    let (plan, r) = j
        .bind_native_mna_driven_schedule_v2(&permit, &t, &m, &NO)
        .unwrap();
    assert_eq!(r.descriptor.last_time_bits, 0.004_f64.to_bits());
    assert_eq!(plan.times()[1].to_bits(), plan.times()[2].to_bits());
    assert_eq!(plan.times()[3].to_bits(), plan.times()[4].to_bits());
    assert_eq!(r.scan_work.authorized, 80);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn direct_step<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenEventPermitV1,
    s: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    right: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
    prev: &NativeMnaDrivenAcceptedStateV1<'j>,
    older: Option<&NativeMnaDrivenAcceptedStateV1<'j>>,
    g: &PinnedF64V1<'j>,
    k: usize,
) -> (
    NativeMnaDrivenAcceptedStateV1<'j>,
    NativeMnaPhysicalReceiptV1,
) {
    let n = g.as_slice().len() as u64;
    match TAGS[k] {
        3 => {
            let (x, r) = j
                .accept_native_mna_driven_event_v1(
                    p,
                    s,
                    g,
                    pr,
                    right.unwrap(),
                    prev,
                    gm(n),
                    policy(),
                    &NO,
                )
                .unwrap();
            assert_eq!(
                r.acceptance.acceptance.physical.history_owner_ids,
                [Some(prev.values().owner_id()), None]
            );
            (x, r.acceptance.acceptance.physical.physical)
        }
        1 => {
            let (x, r) = j
                .accept_native_mna_driven_be_v1(
                    p.driven_mut(),
                    s,
                    g,
                    pr,
                    prev,
                    TIMES[k],
                    gm(n),
                    policy(),
                    &NO,
                )
                .unwrap();
            assert_eq!(
                r.acceptance.physical.history_owner_ids,
                [Some(prev.values().owner_id()), None]
            );
            (x, r.acceptance.physical.physical)
        }
        2 => {
            let older = older.unwrap();
            let (x, r) = j
                .accept_native_mna_driven_bdf2_v1(
                    p.driven_mut(),
                    s,
                    g,
                    pr,
                    prev,
                    older,
                    TIMES[k],
                    gm(n),
                    policy(),
                    &NO,
                )
                .unwrap();
            assert_eq!(
                r.acceptance.acceptance.physical.history_owner_ids,
                [
                    Some(prev.values().owner_id()),
                    Some(older.values().owner_id())
                ]
            );
            (x, r.acceptance.acceptance.physical.physical)
        }
        _ => unreachable!(),
    }
}
#[inline(never)]
fn direct(rl: bool) {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let (raw, pars, ords, nodes) = source_setup(rl);
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(nodes, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ords, &NO).unwrap().0;
    let tm = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let va = j.import_f64(&table(rl, 0), &NO).unwrap().0;
    let vb = j.import_f64(&table(rl, 1), &NO).unwrap().0;
    let vc = j.import_f64(&table(rl, 2), &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vb, &NO)
        .unwrap()
        .0;
    let c = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vc, &NO)
        .unwrap()
        .0;
    let mut active = &a;
    let g = j.import_f64(&vector(rl, 0), &NO).unwrap().0;
    let (mut prev, r) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &s,
            &g,
            &a,
            0.,
            gm(g.as_slice().len() as u64),
            policy(),
            &NO,
        )
        .unwrap();
    energy(rl, 0, r.acceptance.physical.physical);
    assert_eq!(prev.as_slice(), vector(rl, 0));
    let mut older = None;
    for (k, time) in TIMES.iter().enumerate().skip(1) {
        let next = if k == 2 {
            Some(&b)
        } else if k == 4 {
            Some(&c)
        } else {
            None
        };
        let g = j.import_f64(&vector(rl, k), &NO).unwrap().0;
        let (x, physical) = direct_step(
            &j,
            &mut permit,
            &s,
            active,
            next,
            &prev,
            older.as_ref(),
            &g,
            k,
        );
        energy(rl, k, physical);
        assert_eq!(x.as_slice(), vector(rl, k));
        assert_eq!(x.descriptor().state.time_bits, time.to_bits());
        assert_eq!(
            x.descriptor().state.predecessor_lineage_id,
            Some(prev.descriptor().state.lineage_id)
        );
        let old = std::mem::replace(&mut prev, x);
        if let Some(next) = next {
            active = next;
            older = None;
        } else {
            older = Some(old);
        }
    }
}
#[test]
fn independent_direct_lower_rc_rl() {
    direct(false);
    direct(true);
}
#[test]
fn old_v1_equal_time_rejects_before_event_tag() {
    let l = limits();
    let (ctx, permit) = create_native_mna_driven_scheduled_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let e = j
        .bind_native_mna_driven_schedule_v1(&permit, &t, &m, &NO)
        .unwrap_err();
    assert_eq!(
        e.cause,
        NativeMnaDrivenScheduleCauseV1::Input {
            operand: NativeMnaDrivenScheduleOperandV1::Times,
            code: NativeMnaDrivenScheduleCodeV1::NotIncreasing
        }
    );
    assert_eq!(e.ordinal, Some(2));
}
#[inline(never)]
fn conflict<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    c: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    pr: &NativeMnaDriveProgramV1<'_, 'j>,
    bad: &NativeMnaDriveProgramV1<'_, 'j>,
    g: &PinnedF64V1<'j>,
) {
    let before = c.current_descriptor();
    let older = c.older_descriptor();
    let e = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            c,
            s,
            pr,
            Some(bad),
            Some(g),
            gm(3),
            policy(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenTimedEventErrorV1::Event {
        selection,
        error:
            NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error:
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                        error,
                        sample: Some(_),
                    },
            },
    } = e
    else {
        panic!("actual sampled physical contradiction")
    };
    assert_eq!(selection.ordinal, 2);
    assert_eq!(selection.method_tag, 3);
    assert_eq!(selection.work.authorized, 16);
    assert!(matches!(
        error.stage,
        NativeMnaInitialAcceptanceStageV1::Solve | NativeMnaInitialAcceptanceStageV1::Physical
    ));
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Nonlinear(_)
            | NativeMnaInitialAcceptanceCauseV1::Physical(_)
    ));
    assert_eq!(c.current_descriptor(), before);
    assert_eq!(c.older_descriptor(), older);
    assert_eq!(c.current_as_slice(), g.as_slice());
}
#[test]
fn actual_parallel_v_c_failure_retains_history_then_good_event() {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[1, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0, 2], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let va = j.import_f64(&[1., 1., 1., 1.], &NO).unwrap().0;
    let vb = j.import_f64(&[2., 2., 2., 2.], &NO).unwrap().0;
    let vg = j.import_f64(&[1., 2., 1., 2.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vb, &NO)
        .unwrap()
        .0;
    let good = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vg, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let tags = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(&permit, &ts, &tags, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[1., -1., 0.], &NO).unwrap().0;
    let (mut cur, r) = j
        .start_native_mna_driven_timed_event_trajectory_v1(
            &mut permit,
            &plan,
            &s,
            &g,
            &a,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    ph(
        r.acceptance.acceptance.physical.physical,
        [1., 1., 0., 0., 0.5, 0.],
    );
    let q = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &a,
            None,
            Some(&g),
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(matches!(
        q,
        NativeMnaDrivenTimedEventPullV1::Advanced { .. }
    ));
    drop(q);
    let old = cur.current_descriptor();
    let older = cur.older_descriptor();
    let before = ctx.snapshot().unwrap();
    conflict(&j, &mut permit, &mut cur, &s, &a, &b, &g);
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        (
            before.committed_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations
        ),
        (
            after.committed_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations
        )
    );
    let g2 = j.import_f64(&[1., -2., 0.], &NO).unwrap().0;
    let e = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &a,
            Some(&good),
            Some(&g2),
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    let NativeMnaDrivenTimedEventPullV1::Event {
        selection,
        acceptance,
        previous,
        retired,
    } = e
    else {
        panic!("genuine compatible retry")
    };
    assert_eq!(selection.ordinal, 2);
    assert_eq!(previous.descriptor(), old);
    assert_eq!(retired.unwrap().descriptor(), older.unwrap());
    assert_eq!(
        cur.current_descriptor().state.lineage_id,
        old.state.lineage_id + 1
    );
    assert_eq!(cur.current_as_slice(), g2.as_slice());
    ph(
        acceptance.acceptance.acceptance.physical.physical,
        [2., 2., 0., 0., 0.5, 0.],
    );
    assert_eq!(
        acceptance.acceptance.acceptance.physical.physical.energy,
        None
    );
}
