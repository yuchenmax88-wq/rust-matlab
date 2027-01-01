//! N5a3a independent actual authored schedule resource and lineage proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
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
        owners: 96,
        pins: 128,
        reservations: 48,
        metadata_bytes: 1_000_000,
    }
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
fn fail<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("unexpected publication"),
        Err(e) => e,
    }
}
fn policy() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 2,
            max_iterations: 2,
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
fn gate_fee(q: &NativeMnaDrivenOpenAcceptanceReceiptV1) -> u128 {
    assert_eq!(
        q.gauge.descriptor,
        q.acceptance.acceptance.nonlinear.final_eval_descriptor
    );
    assert_eq!(q.rank.matrix, q.canonical.matrix);
    assert_eq!(
        q.canonical.prepaid,
        2 * (u128::from(q.rank.matrix.shape.cols) + 1)
            + u128::from(q.rank.matrix.shape.cols)
            + 4 * u128::from(q.rank.matrix.nnz)
    );
    assert!(matches!(
        q.rank.outcome,
        NativeCscRankOutcomeV1::Proven { .. }
    ));
    q.gauge.work.prepaid + q.canonical.prepaid + q.rank.work.prepaid
}
fn fixed(w: WorkPrepayReceiptV1, n: u128) {
    assert_eq!(
        (
            w.authorized,
            w.prepaid,
            w.actions,
            w.refills,
            w.unused,
            w.barriers
        ),
        (n, n, 1, 1, 0, 1)
    );
}
fn selection(s: NativeMnaDrivenScheduleSelectionReceiptV1, ordinal: u64, time: f64, method: u64) {
    assert_eq!(
        (s.ordinal, s.target_time_bits, s.method_tag),
        (ordinal, time.to_bits(), method)
    );
    fixed(s.work, 16);
}
macro_rules! fixture {
    ($j:ident,$a:ident,$left:ident,$right:ident,$gi:ident,$gb:ident,$ge:ident,$g2:ident,$g3:ident) => {
        let raw = $j
            .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &NO)
            .unwrap()
            .0;
        let par = $j.import_f64(&[1., 0.5, 0., 99.], &NO).unwrap().0;
        let src = $j.bind_native_mna_source_v2(1, &raw, &par, &NO).unwrap();
        let $a = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0, 2], &NO).unwrap().0;
        let t = $j.import_f64(&[0., 1., 2., 3.], &NO).unwrap().0;
        let vl = $j
            .import_f64(&[2., 2.5, 2., 2.5, 2., 2.5, 2., 2.5], &NO)
            .unwrap()
            .0;
        let vr = $j
            .import_f64(&[2., 4., 2., 4., 2., 4.5, 2., 6.5], &NO)
            .unwrap()
            .0;
        let ($left, _) = $j
            .bind_native_mna_drive_program_v2(&$a, &ord, &t, &vl, &NO)
            .unwrap();
        let ($right, _) = $j
            .bind_native_mna_drive_program_v2(&$a, &ord, &t, &vr, &NO)
            .unwrap();
        let $gi = $j.import_f64(&[0., 2.5], &NO).unwrap().0;
        let $gb = $j.import_f64(&[1., 0.5], &NO).unwrap().0;
        let $ge = $j.import_f64(&[1., 2.], &NO).unwrap().0;
        let $g2 = $j.import_f64(&[2., 0.5], &NO).unwrap().0;
        let $g3 = $j.import_f64(&[3., 0.5], &NO).unwrap().0;
    };
}
#[inline(never)]
fn strict_direct() -> u128 {
    let (c, mut p) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, right, gi, gb, ge, _g2, _g3);
    let (i, _) = j
        .accept_native_mna_driven_initial_v1(p.driven_mut(), &a, &gi, &left, 0., gm, pol, &NO)
        .unwrap();
    let (b, _) = j
        .accept_native_mna_driven_be_v1(p.driven_mut(), &a, &gb, &left, &i, 1., gm, pol, &NO)
        .unwrap();
    let w = j.snapshot().unwrap().work_spent;
    let (e, r) = j
        .accept_native_mna_driven_event_v1(&mut p, &a, &ge, &left, &right, &b, gm, pol, &NO)
        .unwrap();
    assert_eq!(e.as_slice(), &[1., 2.]);
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
    assert_eq!(
        r.acceptance
            .acceptance
            .physical
            .physical
            .resistor_absorbed_w,
        2.
    );
    j.snapshot().unwrap().work_spent - w
}
#[inline(never)]
fn direct() -> u128 {
    let (c, mut p) = create_native_mna_driven_open_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, right, gi, gb, ge, _g2, _g3);
    let (i, _) = j
        .accept_native_mna_driven_open_initial_v1(&mut p, &a, &gi, &left, 0., gm, pol, &NO)
        .unwrap();
    let (b, _) = j
        .accept_native_mna_driven_open_be_v1(&mut p, &a, &gb, &left, &i, 1., gm, pol, &NO)
        .unwrap();
    let w = j.snapshot().unwrap().work_spent;
    let (e, r) = j
        .accept_native_mna_driven_open_event_v1(&mut p, &a, &ge, &left, &right, &b, gm, pol, &NO)
        .unwrap();
    assert_eq!(e.as_slice(), &[1., 2.]);
    assert_eq!(
        r.acceptance.acceptance.acceptance.physical.physical.energy,
        None
    );
    assert_eq!(
        r.acceptance
            .acceptance
            .acceptance
            .physical
            .physical
            .resistor_absorbed_w,
        2.
    );
    let actual = j.snapshot().unwrap().work_spent - w;
    assert_eq!(actual, strict_direct() + gate_fee(&r.acceptance));
    actual
}
type T<'p, 'a, 'j> = NativeMnaDrivenOpenTimedEventTrajectoryV1<'p, 'a, 'j>;
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;
type Err = NativeMnaDrivenOpenTimedEventErrorV1;
type Code = NativeMnaDrivenTimedEventInputCodeV1;
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn wrong_right<'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &mut NativeMnaDrivenOpenTimedEventPermitV1,
    tr: &mut T<'_, '_, 'j>,
    a: &NativeMnaStructureV1<'j>,
    left: &NativeMnaDriveProgramV1<'_, 'j>,
    right: Option<&NativeMnaDriveProgramV1<'_, 'j>>,
    ord: u64,
    t: f64,
    tag: u64,
    code: Code,
) {
    // Shared job lifetimes across program, structure and cursor (explicit below).
    let (gm, pol) = policy();
    let old = tr.current_descriptor();
    let older = tr.older_descriptor();
    let b = live(c);
    let w = j.snapshot().unwrap().work_spent;
    let Err::Input {
        selection: s,
        code: actual,
    } = fail(j.pull_native_mna_driven_open_timed_event_trajectory_v1(
        p, tr, a, left, right, None, gm, pol, &NO,
    ))
    else {
        panic!("wrong right argument not diagnosed")
    };
    assert_eq!(actual, code);
    selection(s.unwrap(), ord, t, tag);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 16);
    assert_eq!(live(c), b);
    assert_eq!(tr.current_descriptor(), old);
    assert_eq!(tr.older_descriptor(), older);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn ordinary<'j>(
    j: &'j JobBudgetV1,
    p: &mut NativeMnaDrivenOpenTimedEventPermitV1,
    tr: &mut T<'_, '_, 'j>,
    a: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    ord: u64,
    time: f64,
    tag: u64,
) {
    let (gm, pol) = policy();
    let prev = tr.current_descriptor();
    let older = tr.older_descriptor();
    let result = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            p,
            tr,
            a,
            program,
            None,
            Some(guess),
            gm,
            pol,
            &NO,
        )
        .unwrap();
    let Pull::Advanced {
        selection: s,
        acceptance,
        retired,
    } = result
    else {
        panic!("not one genuine endpoint")
    };
    selection(s, ord, time, tag);
    gate_fee(&acceptance);
    assert_eq!(tr.current_descriptor().state.step_index, ord);
    assert_eq!(
        tr.current_descriptor().state.predecessor_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert_eq!(tr.older_descriptor(), Some(prev));
    assert_eq!(
        retired
            .as_ref()
            .map(NativeMnaDrivenRetiredStateV1::descriptor),
        older
    );
    assert_eq!(tr.current_as_slice(), guess.as_slice());
    assert_eq!(tr.current_values().owner_id(), guess.owner_id());
    if tag == 2 {
        let r = acceptance;
        assert_eq!(r.older_lineage_id, Some(older.unwrap().state.lineage_id));
        assert_eq!(
            r.acceptance
                .acceptance
                .physical
                .physical
                .resistor_absorbed_w,
            18.
        );
    }
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn event<'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &mut NativeMnaDrivenOpenTimedEventPermitV1,
    tr: &mut T<'_, '_, 'j>,
    a: &NativeMnaStructureV1<'j>,
    left: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    expect: u128,
) -> u128 {
    let (gm, pol) = policy();
    let prev = tr.current_descriptor();
    let older = tr.older_descriptor();
    let b = live(c);
    let w = j.snapshot().unwrap().work_spent;
    let result = j.pull_native_mna_driven_open_timed_event_trajectory_v1(
        p,
        tr,
        a,
        left,
        Some(right),
        Some(guess),
        gm,
        pol,
        &NO,
    );
    let paid = j.snapshot().unwrap().work_spent - w;
    if expect != 0 && paid != expect {
        let Err::Event {
            selection: s,
            error,
        } = fail(result)
        else {
            panic!("one-short should be actual Event error")
        };
        selection(s, 2, 1., 3);
        assert!(
            matches!(error.cause,NativeMnaDrivenOpenEventAcceptanceCauseV1::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower{error:NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,..}}) if error.stage==NativeMnaInitialAcceptanceStageV1::Publish&&matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit))
        );
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        assert_eq!(live(c), b);
        return paid;
    }
    let Pull::Event {
        selection: s,
        acceptance: r,
        previous,
        retired,
    } = result.unwrap()
    else {
        panic!("required actual Event")
    };
    selection(s, 2, 1., 3);
    gate_fee(&r.acceptance);
    assert_eq!(previous.descriptor(), prev);
    assert_eq!(
        retired
            .as_ref()
            .map(NativeMnaDrivenRetiredStateV1::descriptor),
        older
    );
    assert_eq!(previous.as_slice(), &[1., 0.5]);
    assert_eq!(retired.as_ref().unwrap().as_slice(), &[0., 2.5]);
    let now = tr.current_descriptor();
    assert_eq!(now.program, right.descriptor());
    assert_eq!(now.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(now.state.time_bits, prev.state.time_bits);
    assert_eq!(now.state.h_bits, None);
    assert_eq!(now.state.step_index, 2);
    assert_eq!(now.state.lineage_id, 3);
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert_eq!(tr.older_descriptor(), None);
    assert_eq!(tr.current_values().owner_id(), guess.owner_id());
    assert_eq!(tr.current_as_slice(), &[1., 2.]);
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(r.acceptance.acceptance.acceptance.state, now.state);
    assert_eq!(
        r.acceptance.previous_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert!(r.acceptance.older_lineage_id.is_none());
    let physical = r.acceptance.acceptance.acceptance.physical.physical;
    assert_eq!(physical.energy, None);
    assert_eq!(
        (
            physical.source_delivered_w,
            physical.resistor_absorbed_w,
            physical.capacitor_absorbed_w
        ),
        (4., 2., 2.)
    );
    assert_eq!(live(c), b);
    drop(previous);
    drop(retired);
    assert_eq!(live(c), b); // guesses still own these actual pins
    paid
}
fn timed(cap: Option<u128>, event_cost: u128, large: bool) -> u128 {
    let (c, mut p) = create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(cap.unwrap_or(W)), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, right, gi, gb, ge, g2, g3);
    let (mut ts, mut ms) = (vec![0., 1., 1., 2., 3.], vec![0, 1, 3, 1, 2]);
    if large {
        ts.truncate(4);
        ms.truncate(4);
        ts.push(2.);
        ms.push(3);
        while ts.len() < 100_000 {
            let last = *ts.last().unwrap();
            ts.push(last + 1.);
            ms.push(1);
        }
    }
    let t = j.import_f64(&ts, &NO).unwrap().0;
    let m = j.import_u64(&ms, &NO).unwrap().0;
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let (plan, r) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&p, &t, &m, &NO)
        .unwrap();
    assert_eq!(r.descriptor.schema_version, 2);
    assert_eq!(r.descriptor.count, ts.len() as u64);
    fixed(r.metadata_work, 64);
    let n = ts.len() as u128;
    assert_eq!(
        (
            r.scan_work.authorized,
            r.scan_work.prepaid,
            r.scan_work.actions,
            r.scan_work.refills,
            r.scan_work.unused
        ),
        (16 * n, 16 * n, n, (16 * n).div_ceil(4096), 0)
    );
    assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + 16 * n);
    assert_eq!(live(&c), b);
    let (mut tr, initial) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p, &plan, &a, &gi, &left, gm, pol, &NO,
        )
        .unwrap();
    selection(initial.selection, 0, 0., 0);
    gate_fee(&initial.acceptance);
    assert_eq!(tr.current_descriptor().state.lineage_id, 1);
    wrong_right(
        &j,
        &c,
        &mut p,
        &mut tr,
        &a,
        &left,
        Some(&right),
        1,
        1.,
        1,
        Code::UnexpectedRightProgram,
    );
    ordinary(&j, &mut p, &mut tr, &a, &left, &gb, 1, 1., 1);
    wrong_right(
        &j,
        &c,
        &mut p,
        &mut tr,
        &a,
        &left,
        None,
        2,
        1.,
        3,
        Code::MissingRightProgram,
    );
    let old = tr.current_descriptor();
    let older = tr.older_descriptor();
    let w = j.snapshot().unwrap().work_spent;
    let b = live(&c);
    let err = fail(j.pull_native_mna_driven_open_timed_event_trajectory_v1(
        &mut p,
        &mut tr,
        &a,
        &right,
        Some(&right),
        Some(&ge),
        gm,
        pol,
        &NO,
    ));
    assert!(
        matches!(err,Err::Program{error}if error.stage==NativeMnaDriveStageV1::Bind&&matches!(error.cause,NativeMnaDriveCauseV1::Input{operand:NativeMnaDriveOperandV1::Program,code:NativeMnaDriveCodeV1::WrongSource,..}))
    );
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(&c), b);
    assert_eq!(tr.current_descriptor(), old);
    assert_eq!(tr.older_descriptor(), older);
    let before = j.snapshot().unwrap().work_spent;
    let paid = event(&j, &c, &mut p, &mut tr, &a, &left, &right, &ge, event_cost);
    if cap.is_some() {
        assert!(paid < event_cost);
        return before;
    }
    assert_eq!(paid, event_cost);
    let old_bytes = gi.capacity_bytes() + gb.capacity_bytes();
    let z = live(&c);
    drop(gi);
    drop(gb);
    let zz = live(&c);
    assert_eq!((zz.0, zz.2, zz.3), (z.0 - old_bytes, z.2 - 2, z.3 - 2));
    if large {
        assert_eq!(tr.current_descriptor().state.step_index, 2);
        return before;
    }
    ordinary(&j, &mut p, &mut tr, &a, &right, &g2, 3, 2., 1);
    ordinary(&j, &mut p, &mut tr, &a, &right, &g3, 4, 3., 2);
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let prev = tr.current_descriptor();
    for _ in 0..2 {
        assert!(matches!(
            j.pull_native_mna_driven_open_timed_event_trajectory_v1(
                &mut p, &mut tr, &a, &right, None, None, gm, pol, &NO
            )
            .unwrap(),
            Pull::Finished { last_step_index: 4 }
        ));
    }
    assert!(matches!(
        fail(j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut tr,
            &a,
            &right,
            Some(&left),
            None,
            gm,
            pol,
            &NO
        )),
        Err::Input {
            selection: None,
            code: Code::UnexpectedRightProgram
        }
    ));
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(&c), b);
    assert_eq!(tr.current_descriptor(), prev);
    before
}
#[test]
fn n5b2d_r_actual_timed_event_exact_delta_and_publish_one_short() {
    let cost = direct() + 16;
    let w = timed(None, cost, false);
    timed(Some(w + cost - 1), cost, false);
}
#[test]
fn n5b2d_r_100k_authored_rows_not_100k_steps() {
    let cost = direct() + 16;
    timed(None, cost, true);
}
#[test]
fn n5b2d_r_exact_new_metadata_quote() {
    let q = quote_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
    )
    .unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1
    );
    assert_eq!(
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1.len(),
        9
    );
    assert!(
        NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1
            .into_iter()
            .all(|r| r as u64 <= q.metadata.shell_bytes)
    );
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(
        create_native_mna_driven_open_timed_event_context_v1(
            ResourceRequestV1::ExplicitV1(lim(W)),
            s,
            &NO
        )
        .is_ok()
    );
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_driven_open_timed_event_context_v1(ResourceRequestV1::ExplicitV1(lim(W)),s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
// Independent actual source-authentication regression; both contexts build
// the very same descriptor and owner slots, but the supplied structure
// belongs to a different live context. No fabricated descriptor.
#[inline(never)]
fn reject_foreign_matching_structure<'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &mut NativeMnaDrivenOpenTimedEventPermitV1,
    tr: &mut T<'_, '_, 'j>,
    foreign: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
) {
    let (gm, pol) = policy();
    let prev = tr.current_descriptor();
    let older = tr.older_descriptor();
    let b = live(c);
    let w = j.snapshot().unwrap().work_spent;
    let e = fail(j.pull_native_mna_driven_open_timed_event_trajectory_v1(
        p, tr, foreign, program, None, None, gm, pol, &NO,
    ));
    let Err::Schedule { error: e } = e else {
        panic!("actual supplied foreign structure must fail preselect")
    };
    assert_eq!(e.stage, NativeMnaDrivenScheduleStageV1::Bind);
    assert_eq!(
        e.cause,
        NativeMnaDrivenScheduleCauseV1::Input {
            operand: NativeMnaDrivenScheduleOperandV1::Current,
            code: NativeMnaDrivenScheduleCodeV1::ForeignContext
        }
    );
    assert_eq!(
        (
            e.ordinal,
            e.target_time_bits,
            e.method_tag,
            e.metadata_work,
            e.active_work
        ),
        (None, None, None, None, None)
    );
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(c), b);
    assert_eq!(tr.current_descriptor(), prev);
    assert_eq!(tr.older_descriptor(), older);
}
#[test]
fn n5b2d_r_foreign_actual_structure_id_collision_nonterminal_and_terminal() {
    let (c, mut p) = create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, _right, gi, gb, _ge, _g2, _g3);
    let (d, _permit) = create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let other = d.open_job(lim(W), &NO).unwrap();
    let fr = other
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X], &NO)
        .unwrap()
        .0;
    let fp = other.import_f64(&[1., 0.5, 0., 99.], &NO).unwrap().0;
    let fs = other.bind_native_mna_source_v2(1, &fr, &fp, &NO).unwrap();
    let foreign = other.compile_native_mna_structure_v1(&fs, &NO).unwrap();
    assert_eq!(foreign.receipt(), a.receipt());
    assert!(!std::ptr::eq(
        foreign.source_records().as_slice(),
        a.source_records().as_slice()
    ));
    assert!(!std::ptr::eq(
        foreign.source_parameters().as_slice(),
        a.source_parameters().as_slice()
    ));
    let ft = live(&d);
    let fw = other.snapshot().unwrap().work_spent;
    let t = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1], &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&p, &t, &m, &NO)
        .unwrap();
    let (mut tr, _) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p, &plan, &a, &gi, &left, gm, pol, &NO,
        )
        .unwrap();
    reject_foreign_matching_structure(&j, &c, &mut p, &mut tr, &foreign, &left);
    ordinary(&j, &mut p, &mut tr, &a, &left, &gb, 1, 1., 1);
    reject_foreign_matching_structure(&j, &c, &mut p, &mut tr, &foreign, &left);
    let w = j.snapshot().unwrap().work_spent;
    let b = live(&c);
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p, &mut tr, &a, &left, None, None, gm, pol, &NO
        )
        .unwrap(),
        Pull::Finished { last_step_index: 1 }
    ));
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(&c), b);
    assert_eq!(other.snapshot().unwrap().work_spent, fw);
    assert_eq!(live(&d), ft);
}
#[test]
fn n5b2d_r_real_100k_chain_event_and_restart() {
    let n = 100_000u64;
    let mut l = lim(2_000_000_000);
    l.resident_bytes = 192 << 20;
    l.payload_bytes = 144 * n + 80;
    let mut ss = slots();
    ss.metadata_bytes = 4_000_000;
    let (c, mut p) = create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        ss,
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let mut pack = Vec::new();
    let mut ord = Vec::new();
    for i in 0..n {
        pack.extend([10, i, i + 1, X, X]);
    }
    for i in 0..n {
        pack.extend([10, i, n, X, X]);
        ord.push(n + i);
    }
    let raw = j.import_u64(&pack, &NO).unwrap().0;
    let params = j.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(n, &raw, &params, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let lv = j.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let rv = j.import_f64(&vec![-0.; 2 * n as usize], &NO).unwrap().0;
    let (left, _) = j
        .bind_native_mna_drive_program_v2(&st, &o, &t, &lv, &NO)
        .unwrap();
    let (right, _) = j
        .bind_native_mna_drive_program_v3(&st, &o, &t, &rv, &NO)
        .unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 1., 1., 2.], &NO).unwrap().0;
    let ms = j.import_u64(&[0, 1, 3, 1], &NO).unwrap().0;
    let (plan, bind) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&p, &ts, &ms, &NO)
        .unwrap();
    fixed(bind.metadata_work, 64);
    assert_eq!(bind.scan_work.authorized, 64);
    let (g, nl) = policy();
    let base = live(&c);
    assert_eq!(base.5, 144 * n + 80);
    let (mut cursor, i) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p, &plan, &st, &x, &left, g, nl, &NO,
        )
        .unwrap();
    selection(i.selection, 0, 0., 0);
    gate_fee(&i.acceptance);
    let b = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut cursor,
            &st,
            &left,
            None,
            None,
            g,
            nl,
            &NO,
        )
        .unwrap();
    let Pull::Advanced {
        selection: s,
        acceptance,
        retired,
    } = b
    else {
        panic!("real BE")
    };
    selection(s, 1, 1., 1);
    gate_fee(&acceptance);
    assert!(retired.is_none());
    let previous = cursor.current_descriptor();
    let older = cursor.older_descriptor().unwrap();
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut cursor,
            &st,
            &left,
            Some(&right),
            None,
            g,
            nl,
            &NO,
        )
        .unwrap();
    let Pull::Event {
        selection: s,
        acceptance: e,
        previous: a,
        retired: b,
    } = e
    else {
        panic!("real Event")
    };
    selection(s, 2, 1., 3);
    assert_eq!(a.descriptor(), previous);
    assert_eq!(b.as_ref().unwrap().descriptor(), older);
    assert_eq!(e.previous_program, left.descriptor());
    assert_eq!(e.acceptance.previous_lineage_id, Some(2));
    let q = e.acceptance;
    gate_fee(&q);
    assert_eq!(
        (
            q.gauge.records_scanned,
            q.gauge.open_devices,
            q.gauge.constraint_edges,
            q.gauge.merged_edges,
            q.gauge.checked_nodes
        ),
        (2 * n, n, n, n, n)
    );
    assert_eq!(q.canonical.matrix.nnz, 3 * n - 2);
    assert_eq!(q.rank.strict_rows, 1);
    assert_eq!(q.rank.reached_rows, n);
    assert!(
        matches!(q.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.descriptor.program==right.descriptor()&&r.descriptor.target_time_bits==1f64.to_bits()&&r.initialized_values==n&&r.actual_capacity_bytes==8*n)
    );
    assert!(q.acceptance.acceptance.physical.physical.energy.is_none());
    assert!(cursor.older_descriptor().is_none());
    assert_eq!(cursor.current_descriptor().state.lineage_id, 3);
    assert_eq!(cursor.current_as_slice(), x.as_slice());
    assert_eq!(live(&c), base);
    drop(a);
    drop(b);
    let next = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut cursor,
            &st,
            &right,
            None,
            None,
            g,
            nl,
            &NO,
        )
        .unwrap();
    let Pull::Advanced {
        selection: s,
        acceptance: q,
        retired,
    } = next
    else {
        panic!("right BE restart")
    };
    selection(s, 3, 2., 1);
    gate_fee(&q);
    assert!(retired.is_none());
    assert_eq!(cursor.older_descriptor().unwrap().state.lineage_id, 3);
    assert_eq!(cursor.current_descriptor().state.lineage_id, 4);
    assert_eq!(cursor.current_as_slice(), x.as_slice());
    let w = j.snapshot().unwrap().work_spent;
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut p,
            &mut cursor,
            &st,
            &right,
            None,
            None,
            g,
            nl,
            &NO
        )
        .unwrap(),
        Pull::Finished { last_step_index: 3 }
    ));
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    drop(cursor);
    assert_eq!(live(&c), base);
}
