//! N5a3b1 independent pre-code immutable timed roster, real positive G.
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
const TIMES: [f64; 8] = [0., 1., 1., 2., 2., 3., 4., 4.];
const TAGS: [u64; 8] = [0, 1, 3, 1, 3, 1, 2, 3];
const Y: [f64; 8] = [1., 1., 1., 2., 2., 1.25, 1., 1.];
const Z: [f64; 8] = [0., 0., 1.5, 1., -3., -0.75, 0., 0.];
const SOURCE: [f64; 8] = [3., 3., 2., 4., 6., 15. / 4., 3., 3.];
const PASSIVE: [f64; 8] = [3., 3., 0.5, 2., 12., 75. / 16., 3., 3.];
const GA: [f64; 4] = [3., 3., 3., 3.];
const GB: [f64; 4] = [0.5, 2., 0.5, 2.];
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
type Cur<'r, 'a, 'j> = NativeMnaDrivenTimedEventRosterCursorV1<'r, 'a, 'j>;
type Permit = NativeMnaDrivenTimedEventRosterPermitV1;
type Err = NativeMnaDrivenTimedEventRosterErrorV1;
type Code = NativeMnaDrivenTimedEventRosterCodeV1;
type Cause = NativeMnaDrivenTimedEventRosterCauseV1;
type Stage = NativeMnaDrivenTimedEventRosterStageV1;
fn energy(k: usize, p: NativeMnaPhysicalReceiptV1) {
    ph(
        p,
        [SOURCE[k], PASSIVE[k], Y[k] * Z[k], 0., Y[k] * Y[k] / 2., 0.],
    );
    match TAGS[k] {
        0 | 3 => assert_eq!(p.energy, None),
        1 => {
            let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
                panic!("actual BE")
            };
            assert_eq!(
                (e.source_work_j, e.resistor_work_j),
                (SOURCE[k], PASSIVE[k])
            );
            assert_eq!(
                (e.capacitor_change_j, e.capacitor_be_damping_j),
                (
                    (Y[k] * Y[k] - Y[k - 1] * Y[k - 1]) / 2.,
                    (Y[k] - Y[k - 1]).powi(2) / 2.
                )
            );
        }
        2 => {
            let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = p.energy else {
                panic!("actual BDF2")
            };
            assert_eq!(
                (
                    e.source_work_j,
                    e.resistor_work_j,
                    e.capacitor_change_j,
                    e.capacitor_discrete_defect_j
                ),
                (3., 3., -9. / 32., 9. / 32.)
            );
        }
        _ => unreachable!(),
    }
}
fn row<'a, 'j>(k: u64, p: &'a NativeMnaDriveProgramV1<'a, 'j>) -> Row<'a, 'j> {
    Row {
        schedule_ordinal: k,
        right_program: p,
    }
}
fn select(
    q: NativeMnaDrivenScheduleSelectionReceiptV1,
    k: usize,
    plan: NativeMnaDrivenScheduleDescriptorV1,
) {
    assert_eq!(
        (
            q.ordinal,
            q.method_tag,
            q.target_time_bits,
            q.work.authorized,
            q.owner_ids
        ),
        (k as u64, TAGS[k], TIMES[k].to_bits(), 16, plan.owner_ids)
    );
}
#[inline(never)]
fn score_outcome(
    k: usize,
    plan: NativeMnaDrivenScheduleDescriptorV1,
    previous: NativeMnaDrivenAcceptedStateDescriptorV1,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    now: NativeMnaDrivenAcceptedStateDescriptorV1,
    now_older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    out: NativeMnaDrivenTimedEventPullV1<'_>,
) {
    assert_eq!(now.state.step_index, k as u64);
    assert_eq!(now.state.lineage_id, previous.state.lineage_id + 1);
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(previous.state.lineage_id)
    );
    assert_eq!(now.state.time_bits, TIMES[k].to_bits());
    match out {
        NativeMnaDrivenTimedEventPullV1::Event {
            selection,
            acceptance,
            previous: retained,
            retired,
        } => {
            select(selection, k, plan);
            assert_eq!(TAGS[k], 3);
            assert_eq!(now.state.method, IM::Event);
            assert_eq!(now.state.h_bits, None);
            assert_eq!(now.state.time_bits, previous.state.time_bits);
            assert_eq!(retained.descriptor(), previous);
            assert_eq!(retained.values().owner_id(), previous.state.x_owner_id);
            assert_eq!(retained.as_slice(), [Y[k - 1], Z[k - 1]]);
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(
                retired.as_ref().map(|x| x.values().owner_id()),
                older.map(|x| x.state.x_owner_id)
            );
            assert_eq!(now_older, None);
            assert_eq!(Y[k], retained.as_slice()[0]);
            assert_eq!(acceptance.previous_program, previous.program);
            assert_eq!(acceptance.acceptance.program, now.program);
            assert_eq!(acceptance.acceptance.acceptance.state, now.state);
            assert_eq!(
                acceptance.acceptance.acceptance.physical.history_owner_ids,
                [Some(previous.state.x_owner_id), None]
            );
            assert_eq!(
                acceptance
                    .acceptance
                    .acceptance
                    .initial_evaluation
                    .coefficient_work,
                None
            );
            energy(k, acceptance.acceptance.acceptance.physical.physical);
        }
        NativeMnaDrivenTimedEventPullV1::Advanced { selection, advance } => {
            select(selection, k, plan);
            assert_eq!(now_older, Some(previous));
            assert_eq!(now.program, previous.program);
            assert_eq!(now.state.h_bits, Some(1_f64.to_bits()));
            assert_eq!(
                advance
                    .retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert_eq!(
                advance.retired.as_ref().map(|x| x.values().owner_id()),
                older.map(|x| x.state.x_owner_id)
            );
            match advance.receipt {
                NativeMnaDrivenTrajectoryStepReceiptV1::BackwardEuler(r) => {
                    assert_eq!(TAGS[k], 1);
                    assert_eq!(now.state.method, IM::BackwardEuler);
                    assert_eq!(r.acceptance.state, now.state);
                    assert_eq!(
                        r.acceptance.physical.history_owner_ids,
                        [Some(previous.state.x_owner_id), None]
                    );
                    energy(k, r.acceptance.physical.physical);
                }
                NativeMnaDrivenTrajectoryStepReceiptV1::Bdf2(r) => {
                    assert_eq!(TAGS[k], 2);
                    assert_eq!(now.state.method, IM::Bdf2);
                    assert_eq!(r.acceptance.acceptance.state, now.state);
                    assert_eq!(
                        r.acceptance.acceptance.physical.history_owner_ids,
                        [
                            Some(previous.state.x_owner_id),
                            older.map(|x| x.state.x_owner_id)
                        ]
                    );
                    assert_eq!(
                        (r.previous_lineage_id, r.older_lineage_id),
                        (previous.state.lineage_id, older.unwrap().state.lineage_id)
                    );
                    energy(k, r.acceptance.acceptance.physical.physical);
                }
            }
        }
        _ => panic!("actual transition expected"),
    }
}
#[inline(never)]
fn roster_pull<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    cur: &mut Cur<'_, '_, 'j>,
    k: usize,
    expected_program: NativeMnaDriveProgramDescriptorV1,
    g: &PinnedF64V1<'j>,
) {
    let previous = cur.current_descriptor();
    let older = cur.older_descriptor();
    let plan = cur.schedule_descriptor();
    let result = j
        .pull_native_mna_driven_timed_event_roster_v1(p, cur, Some(g), gm(2), policy(), &NO)
        .unwrap();
    let now = cur.current_descriptor();
    assert_eq!(now.program, expected_program);
    assert_eq!(cur.active_program(), expected_program);
    assert_eq!(cur.current_as_slice(), [Y[k], Z[k]]);
    assert_eq!(cur.current_values().owner_id(), now.state.x_owner_id);
    if TAGS[k] == 3 {
        let q = result.selection.expect("actual paid sparse row");
        let (i, w) = match k {
            2 => (0, 128),
            4 => (1, 64),
            7 => (2, 128),
            _ => unreachable!(),
        };
        assert_eq!(
            (
                q.row_index,
                q.schedule_ordinal,
                q.work.authorized,
                q.right_program
            ),
            (i, k as u64, w, expected_program)
        );
        assert_eq!(q.work.actions, w / 64);
    } else {
        assert!(result.selection.is_none());
    }
    score_outcome(
        k,
        plan,
        previous,
        older,
        now,
        cur.older_descriptor(),
        result.outcome,
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn direct_pull<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenTimedEventPermitV1,
    cur: &mut NativeMnaDrivenTimedEventTrajectoryV1<'_, '_, 'j>,
    s: &NativeMnaStructureV1<'j>,
    active: &NativeMnaDriveProgramV1<'_, 'j>,
    right: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
    g: &PinnedF64V1<'j>,
    k: usize,
) {
    let previous = cur.current_descriptor();
    let older = cur.older_descriptor();
    let plan = cur.schedule_descriptor();
    let out = j
        .pull_native_mna_driven_timed_event_trajectory_v1(
            p,
            cur,
            s,
            active,
            right,
            Some(g),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(cur.current_as_slice(), [Y[k], Z[k]]);
    score_outcome(
        k,
        plan,
        previous,
        older,
        cur.current_descriptor(),
        cur.older_descriptor(),
        out,
    );
}
#[inline(never)]
fn finish<'j>(j: &'j JobBudgetV1, p: &mut Permit, cur: &mut Cur<'_, '_, 'j>, last: u64) {
    let d = cur.current_descriptor();
    let older = cur.older_descriptor();
    let before = j.snapshot().unwrap();
    for _ in 0..2 {
        let r = j
            .pull_native_mna_driven_timed_event_roster_v1(p, cur, None, gm(2), policy(), &NO)
            .unwrap();
        assert!(r.selection.is_none());
        assert!(
            matches!(r.outcome,NativeMnaDrivenTimedEventPullV1::Finished{last_step_index} if last_step_index==last)
        );
        assert_eq!(cur.current_descriptor(), d);
        assert_eq!(cur.older_descriptor(), older);
        assert_eq!(j.snapshot().unwrap().work_spent, before.work_spent);
    }
}
#[inline(never)]
fn run(count: usize, pulls: usize, compare_direct: bool) {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[4., 1., 1., 9.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0, 2], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let va = j.import_f64(&GA, &NO).unwrap().0;
    let vb = j.import_f64(&GB, &NO).unwrap().0;
    let vc = j.import_f64(&GA, &NO).unwrap().0;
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
    assert_eq!(a.values(), c.values());
    assert_ne!(
        a.descriptor().drive_owner_ids,
        c.descriptor().drive_owner_ids
    );
    let mut times = TIMES[..count.min(8)].to_vec();
    let mut tags = TAGS[..count.min(8)].to_vec();
    for k in 8..count {
        times.push((k - 3) as f64);
        tags.push(1);
    }
    let ts = j.import_f64(&times, &NO).unwrap().0;
    let tg = j.import_u64(&tags, &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(permit.timed_mut(), &ts, &tg, &NO)
        .unwrap()
        .0;
    let full = [row(2, &b), row(4, &a), row(7, &c)];
    let rows = if count == 1 { &full[..0] } else { &full[..] };
    let pre = ctx.snapshot().unwrap();
    let (roster, r) = j
        .bind_native_mna_driven_timed_event_roster_v1(&permit, &plan, &s, &a, rows, &NO)
        .unwrap();
    assert_eq!(r.descriptor, roster.descriptor());
    assert_eq!(r.descriptor.schedule, plan.descriptor());
    assert_eq!(r.descriptor.source, s.receipt().source);
    assert_eq!(r.descriptor.structure_owner_ids, s.receipt().owner_ids);
    assert_eq!(r.descriptor.initial_program, a.descriptor());
    assert_eq!(r.descriptor.row_count, rows.len() as u64);
    assert_eq!(
        r.descriptor.borrowed_row_bytes,
        std::mem::size_of_val(rows) as u128
    );
    assert_eq!(r.metadata.authorized, 64);
    assert_eq!(
        r.scan.authorized,
        16 * count as u128 + 64 * rows.len() as u128
    );
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, 64 + r.scan.authorized);
    assert_eq!(
        (post.live_owners, post.live_pin_slots, post.committed_bytes),
        (pre.live_owners, pre.live_pin_slots, pre.committed_bytes)
    );
    let g = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let (mut cur, i) = j
        .start_native_mna_driven_timed_event_roster_v1(
            &mut permit,
            &roster,
            &g,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    select(i.selection, 0, plan.descriptor());
    assert_eq!(
        cur.current_descriptor().state,
        i.acceptance.acceptance.state
    );
    assert_eq!(cur.current_as_slice(), [1., 0.]);
    assert_eq!(cur.active_program(), a.descriptor());
    assert_eq!(cur.roster_descriptor(), roster.descriptor());
    assert!(cur.older_descriptor().is_none());
    energy(0, i.acceptance.acceptance.physical.physical);
    drop(g);
    for k in 1..=pulls {
        let pr = if k < 2 {
            &a
        } else if k < 4 {
            &b
        } else if k < 7 {
            &a
        } else {
            &c
        };
        let g = j.import_f64(&[Y[k], Z[k]], &NO).unwrap().0;
        roster_pull(&j, &mut permit, &mut cur, k, pr.descriptor(), &g);
        drop(g);
    }
    if count == pulls + 1 {
        finish(&j, &mut permit, &mut cur, pulls as u64);
    } else {
        assert_eq!(cur.current_descriptor().state.step_index, pulls as u64);
        assert_eq!(cur.roster_descriptor().schedule.count, count as u64);
        assert_eq!(
            cur.current_descriptor().state.time_bits,
            TIMES[pulls].to_bits()
        );
        assert!(cur.current_descriptor().state.step_index + 1 < count as u64);
    }
    drop(cur);
    if compare_direct {
        let g = j.import_f64(&[1., 0.], &NO).unwrap().0;
        let (mut direct, i) = j
            .start_native_mna_driven_timed_event_trajectory_v1(
                permit.timed_mut(),
                &plan,
                &s,
                &g,
                &a,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        energy(0, i.acceptance.acceptance.physical.physical);
        assert_eq!(direct.current_as_slice(), [1., 0.]);
        let mut active = &a;
        for k in 1..8 {
            let next = match k {
                2 => Some(&b),
                4 => Some(&a),
                7 => Some(&c),
                _ => None,
            };
            let g = j.import_f64(&[Y[k], Z[k]], &NO).unwrap().0;
            direct_pull(&j, permit.timed_mut(), &mut direct, &s, active, next, &g, k);
            if let Some(next) = next {
                active = next;
            }
        }
        let x = j
            .pull_native_mna_driven_timed_event_trajectory_v1(
                permit.timed_mut(),
                &mut direct,
                &s,
                active,
                None,
                None,
                gm(2),
                policy(),
                &NO,
            )
            .unwrap();
        assert!(matches!(
            x,
            NativeMnaDrivenTimedEventPullV1::Finished { last_step_index: 7 }
        ));
    }
}
#[test]
fn actual_three_events_reuse_and_equal_generation() {
    run(8, 7, true);
}
#[test]
fn empty_event_roster_initial_only() {
    run(1, 0, false);
}
#[test]
#[ignore = "actual 100k authored rows; only first four actual physical transitions"]
fn actual_100k_rows_sparse_roster() {
    run(100_000, 4, false);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn bind_error<'a, 'j>(
    j: &'j JobBudgetV1,
    p: &Permit,
    plan: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
    s: &'a NativeMnaStructureV1<'j>,
    a: &'a NativeMnaDriveProgramV1<'a, 'j>,
    rows: &'a [Row<'a, 'j>],
    want: Code,
    ord: Option<u64>,
    index: Option<u64>,
    actual: Option<u64>,
    authorized: u128,
    counts: (u64, u64),
) {
    let e = j
        .bind_native_mna_driven_timed_event_roster_v1(p, plan, s, a, rows, &NO)
        .unwrap_err();
    assert_eq!(e.cause, Cause::Input { code: want });
    assert_eq!(
        (e.schedule_ordinal, e.row_index, e.actual_row_ordinal),
        (ord, index, actual)
    );
    assert_eq!((e.schedule_rows_validated, e.roster_rows_validated), counts);
    assert_eq!(e.metadata.unwrap().authorized, 64);
    assert_eq!(e.active_work.unwrap().authorized, authorized);
}
#[test]
fn malformed_missing_extra_misaligned_same_program() {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[1], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let va = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let vb = j.import_f64(&[3., 3.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v1(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vb, &NO)
        .unwrap()
        .0;
    let alias = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    assert_eq!(
        a.descriptor().drive_owner_ids,
        alias.descriptor().drive_owner_ids
    );
    let ts = j.import_f64(&TIMES, &NO).unwrap().0;
    let tg = j.import_u64(&TAGS, &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(permit.timed_mut(), &ts, &tg, &NO)
        .unwrap()
        .0;
    bind_error(
        &j,
        &permit,
        &plan,
        &s,
        &a,
        &[],
        Code::MissingRow,
        Some(2),
        Some(0),
        None,
        48,
        (2, 0),
    );
    bind_error(
        &j,
        &permit,
        &plan,
        &s,
        &a,
        &[row(3, &b)],
        Code::MisalignedRow,
        Some(2),
        Some(0),
        Some(3),
        112,
        (2, 0),
    );
    bind_error(
        &j,
        &permit,
        &plan,
        &s,
        &a,
        &[row(2, &alias)],
        Code::SameProgram,
        Some(2),
        Some(0),
        Some(2),
        112,
        (2, 0),
    );
    bind_error(
        &j,
        &permit,
        &plan,
        &s,
        &a,
        &[row(2, &b), row(2, &a)],
        Code::MisalignedRow,
        Some(4),
        Some(1),
        Some(2),
        208,
        (4, 1),
    );
    bind_error(
        &j,
        &permit,
        &plan,
        &s,
        &a,
        &[row(2, &b), row(4, &a), row(7, &b), row(8, &a)],
        Code::ExtraRow,
        None,
        Some(3),
        None,
        320,
        (8, 3),
    );
}
#[test]
fn genuine_foreign_program_and_foreign_roster() {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let (other, mut op) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let oj = other.open_job(l, &NO).unwrap();
    let raw = [10, 0, 1, X, X, 2, 1, 0, X, X];
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[1], &NO).unwrap().0;
    let tm = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &v, &NO)
        .unwrap()
        .0;
    let ot = oj.import_u64(&raw, &NO).unwrap().0;
    let pp = oj.import_f64(&[1., 2.], &NO).unwrap().0;
    let os = oj.bind_native_mna_source_v2(1, &ot, &pp, &NO).unwrap();
    let os = oj.compile_native_mna_structure_v1(&os, &NO).unwrap();
    let oo = oj.import_u64(&[1], &NO).unwrap().0;
    let otm = oj.import_f64(&[0., 1.], &NO).unwrap().0;
    let ov = oj.import_f64(&[2., 2.], &NO).unwrap().0;
    let foreign = oj
        .bind_native_mna_drive_program_v2(&os, &oo, &otm, &ov, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let tg = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(permit.timed_mut(), &ts, &tg, &NO)
        .unwrap()
        .0;
    let rr = [row(2, &foreign)];
    let e = j
        .bind_native_mna_driven_timed_event_roster_v1(&permit, &plan, &s, &a, &rr, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::RowScan);
    assert!(matches!(
        e.cause,
        Cause::Drive {
            error: NativeMnaDriveErrorV1 {
                cause: NativeMnaDriveCauseV1::Input {
                    code: NativeMnaDriveCodeV1::ForeignContext,
                    ..
                },
                ..
            }
        }
    ));
    assert_eq!(e.active_work.unwrap().authorized, 112);
    assert_eq!((e.schedule_rows_validated, e.roster_rows_validated), (2, 0));
    let g = j.import_f64(&[2.], &NO).unwrap().0;
    let good_v = j.import_f64(&[3., 3.], &NO).unwrap().0;
    let good = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &good_v, &NO)
        .unwrap()
        .0;
    let rr = [row(2, &good)];
    let (roster, _) = j
        .bind_native_mna_driven_timed_event_roster_v1(&permit, &plan, &s, &a, &rr, &NO)
        .unwrap();
    let before = oj.snapshot().unwrap();
    let e = oj
        .start_native_mna_driven_timed_event_roster_v1(&mut op, &roster, &g, gm(1), policy(), &NO)
        .unwrap_err();
    assert!(matches!(
        e,
        Err::Auth {
            cause: Cause::Input {
                code: Code::ForeignRoster
            }
        }
    ));
    assert_eq!(oj.snapshot().unwrap().work_spent, before.work_spent);
}
#[inline(never)]
fn bad_event<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    c: &mut Cur<'_, '_, 'j>,
    g: &PinnedF64V1<'j>,
    bad: NativeMnaDriveProgramDescriptorV1,
) {
    let prior = c.current_descriptor();
    let older = c.older_descriptor();
    let active = c.active_program();
    let e = j
        .pull_native_mna_driven_timed_event_roster_v1(p, c, Some(g), gm(3), policy(), &NO)
        .unwrap_err();
    let Err::Timed {
        selection: Some(q),
        error:
            NativeMnaDrivenTimedEventErrorV1::Event {
                selection,
                error:
                    NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                        error:
                            NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                                error,
                                sample: Some(_),
                            },
                    },
            },
    } = e
    else {
        panic!("actual sampled Event contradiction")
    };
    assert_eq!(
        (
            q.row_index,
            q.schedule_ordinal,
            q.work.authorized,
            q.right_program
        ),
        (0, 2, 64, bad)
    );
    assert_eq!(
        (
            selection.ordinal,
            selection.method_tag,
            selection.work.authorized
        ),
        (2, 3, 16)
    );
    assert!(matches!(
        error.stage,
        NativeMnaInitialAcceptanceStageV1::Solve | NativeMnaInitialAcceptanceStageV1::Physical
    ));
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Nonlinear(_)
            | NativeMnaInitialAcceptanceCauseV1::Physical(_)
    ));
    assert_eq!(c.current_descriptor(), prior);
    assert_eq!(c.older_descriptor(), older);
    assert_eq!(c.active_program(), active);
    assert_eq!(c.current_as_slice(), g.as_slice());
}
#[test]
fn immutable_incompatible_event_retries_same_actual_row() {
    let l = limits();
    let (ctx, mut permit) = create_native_mna_driven_timed_event_roster_context_v1(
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
    let a = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v2(&s, &o, &tm, &vb, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let tags = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let plan = j
        .bind_native_mna_driven_schedule_v2(permit.timed_mut(), &ts, &tags, &NO)
        .unwrap()
        .0;
    let rr = [row(2, &b)];
    let (roster, _) = j
        .bind_native_mna_driven_timed_event_roster_v1(&permit, &plan, &s, &a, &rr, &NO)
        .unwrap();
    let g = j.import_f64(&[1., -1., 0.], &NO).unwrap().0;
    let (mut cur, r) = j
        .start_native_mna_driven_timed_event_roster_v1(
            &mut permit,
            &roster,
            &g,
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    ph(
        r.acceptance.acceptance.physical.physical,
        [1., 1., 0., 0., 0.5, 0.],
    );
    let r = j
        .pull_native_mna_driven_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            Some(&g),
            gm(3),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(r.selection.is_none());
    assert!(matches!(
        r.outcome,
        NativeMnaDrivenTimedEventPullV1::Advanced { .. }
    ));
    drop(r);
    let before = ctx.snapshot().unwrap();
    for _ in 0..2 {
        bad_event(&j, &mut permit, &mut cur, &g, b.descriptor());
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
    }
    assert_eq!(cur.current_descriptor().state.step_index, 1);
    assert_eq!(cur.active_program(), a.descriptor());
}
