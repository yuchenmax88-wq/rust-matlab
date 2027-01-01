//! N5a3b1 independent exact sparse roster resource proof, no fabricated states.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const W: u128 = 100_000_000;
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
type P = NativeMnaDrivenTimedEventRosterPermitV1;
type Cur<'r, 'a, 'j> = NativeMnaDrivenTimedEventRosterCursorV1<'r, 'a, 'j>;
type Err = NativeMnaDrivenTimedEventRosterErrorV1;
type Code = NativeMnaDrivenTimedEventRosterCodeV1;
type Cause = NativeMnaDrivenTimedEventRosterCauseV1;
type Stage = NativeMnaDrivenTimedEventRosterStageV1;
type TP<'j> = NativeMnaDrivenTimedEventPullV1<'j>;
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
fn selector(s: NativeMnaDrivenScheduleSelectionReceiptV1, i: u64, t: f64, m: u64) {
    assert_eq!(
        (s.ordinal, s.target_time_bits, s.method_tag),
        (i, t.to_bits(), m)
    );
    fixed(s.work, 16);
}
fn model_work(total: u128, actions: &[u64]) -> (u128, u128, u128, u128, u64) {
    let (mut paid, mut auth, mut visits, mut refills, mut unused) =
        (0u128, 0u128, 0u128, 0u128, 0u64);
    for &cost in actions {
        if unused < cost {
            let grant = (4096 - unused).min((total - paid) as u64);
            paid += grant as u128;
            unused += grant;
            refills += 1;
        }
        assert!(unused >= cost);
        unused -= cost;
        auth += cost as u128;
        visits += 1;
    }
    (paid, auth, visits, refills, unused)
}
fn exact(w: WorkPrepayReceiptV1, e: (u128, u128, u128, u128, u64)) {
    assert_eq!((w.prepaid, w.authorized, w.actions, w.refills, w.unused), e);
}
macro_rules! fixture {
    ($j:ident,$a:ident,$left:ident,$right:ident,$again:ident,$ga:ident,$gb:ident) => {
        let raw = $j
            .import_u64(&[1, 0, 1, X, X, 10, 0, 1, X, X], &NO)
            .unwrap()
            .0;
        let par = $j.import_f64(&[99., 1.], &NO).unwrap().0;
        let src = $j.bind_native_mna_source_v2(1, &raw, &par, &NO).unwrap();
        let $a = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = $j.import_u64(&[0, 1], &NO).unwrap().0;
        let t = $j.import_f64(&[0., 4.], &NO).unwrap().0;
        let av = $j.import_f64(&[2., 1., 2., 1.], &NO).unwrap().0;
        let bv = $j.import_f64(&[3., 2., 3., 2.], &NO).unwrap().0;
        let cv = $j.import_f64(&[2., 1., 2., 1.], &NO).unwrap().0;
        let ($left, _) = $j
            .bind_native_mna_drive_program_v2(&$a, &o, &t, &av, &NO)
            .unwrap();
        let ($right, _) = $j
            .bind_native_mna_drive_program_v2(&$a, &o, &t, &bv, &NO)
            .unwrap();
        let ($again, _) = $j
            .bind_native_mna_drive_program_v2(&$a, &o, &t, &cv, &NO)
            .unwrap();
        let $ga = $j.import_f64(&[2., -2.], &NO).unwrap().0;
        let $gb = $j.import_f64(&[3., -6.], &NO).unwrap().0;
    };
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn ordinary<'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &mut P,
    tr: &mut Cur<'_, '_, 'j>,
    guess: &PinnedF64V1<'j>,
    ordinal: u64,
    time: f64,
    tag: u64,
) {
    let (gm, pol) = policy();
    let prev = tr.current_descriptor();
    let prior = tr.older_descriptor();
    let ap = tr.active_program();
    let b = live(c);
    let result = j
        .pull_native_mna_driven_timed_event_roster_v1(p, tr, Some(guess), gm, pol, &NO)
        .unwrap();
    assert!(result.selection.is_none());
    let TP::Advanced { selection, advance } = result.outcome else {
        panic!("actual elapsed row")
    };
    selector(selection, ordinal, time, tag);
    assert_eq!(tr.current_descriptor().state.step_index, ordinal);
    assert_eq!(tr.older_descriptor(), Some(prev));
    assert_eq!(tr.active_program(), ap);
    assert_eq!(
        advance
            .retired
            .as_ref()
            .map(NativeMnaDrivenRetiredStateV1::descriptor),
        prior
    );
    assert_eq!(tr.current_values().owner_id(), guess.owner_id());
    assert_eq!(live(c), b);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn event<'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &mut P,
    tr: &mut Cur<'_, '_, 'j>,
    g: &PinnedF64V1<'j>,
    ordinal: u64,
    time: f64,
    row: u64,
    right: NativeMnaDriveProgramDescriptorV1,
    visits: u64,
    short: Option<u128>,
) -> u128 {
    let (gm, pol) = policy();
    let prev = tr.current_descriptor();
    let older = tr.older_descriptor();
    let program = tr.active_program();
    let b = live(c);
    let w = j.snapshot().unwrap().work_spent;
    let result = j.pull_native_mna_driven_timed_event_roster_v1(p, tr, Some(g), gm, pol, &NO);
    let paid = j.snapshot().unwrap().work_spent - w;
    if let Some(cap) = short {
        let Err::Select {
            schedule_selection,
            active_work,
            cause,
        } = fail(result)
        else {
            panic!("lookup one-short must stop before lower")
        };
        selector(schedule_selection, ordinal, time, 3);
        assert!(matches!(cause,Cause::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit));
        let a = active_work.unwrap();
        let expected = if cap == 63 {
            (0, 0, 0, 0, 0)
        } else {
            (127, 64, 1, 1, 63)
        };
        exact(a, expected);
        assert_eq!(paid, 16 + a.prepaid);
        assert_eq!(tr.current_descriptor(), prev);
        assert_eq!(tr.older_descriptor(), older);
        assert_eq!(tr.active_program(), program);
        assert_eq!(live(c), b);
        return paid;
    }
    let result = result.unwrap();
    let s = result.selection.unwrap();
    assert_eq!(
        (s.row_index, s.schedule_ordinal, s.right_program),
        (row, ordinal, right)
    );
    exact(
        s.work,
        (
            128,
            64 * visits as u128,
            visits as u128,
            1,
            128 - 64 * visits,
        ),
    );
    assert_eq!(s.work.barriers, 1);
    let TP::Event {
        selection,
        acceptance,
        previous,
        retired,
    } = result.outcome
    else {
        panic!("required genuine Event")
    };
    selector(selection, ordinal, time, 3);
    assert_eq!(previous.descriptor(), prev);
    assert_eq!(
        retired
            .as_ref()
            .map(NativeMnaDrivenRetiredStateV1::descriptor),
        older
    );
    let now = tr.current_descriptor();
    assert_eq!(now.state.step_index, ordinal);
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert_eq!(now.state.time_bits, prev.state.time_bits);
    assert_eq!(now.state.h_bits, None);
    assert_eq!(now.program, right);
    assert_eq!(tr.active_program(), right);
    assert_eq!(tr.older_descriptor(), None);
    assert_eq!(tr.current_values().owner_id(), g.owner_id());
    assert_eq!(acceptance.previous_program, program);
    assert_eq!(acceptance.acceptance.acceptance.state, now.state);
    let phys = acceptance.acceptance.acceptance.physical.physical;
    assert_eq!(phys.energy, None);
    assert_eq!(
        phys.resistor_absorbed_w,
        if g.as_slice()[0] == 3. { 18. } else { 4. }
    );
    assert_eq!(phys.source_delivered_w, phys.resistor_absorbed_w);
    assert_eq!(live(c), b);
    drop(previous);
    drop(retired);
    assert_eq!(live(c), b);
    paid
}
fn direct_event_cost() -> u128 {
    let (c, mut p) = create_native_mna_driven_event_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, right, _again, ga, gb);
    let (i, _) = j
        .accept_native_mna_driven_initial_v1(p.driven_mut(), &a, &ga, &left, 0., gm, pol, &NO)
        .unwrap();
    let (b, _) = j
        .accept_native_mna_driven_be_v1(p.driven_mut(), &a, &ga, &left, &i, 1., gm, pol, &NO)
        .unwrap();
    let w = j.snapshot().unwrap().work_spent;
    let (e, r) = j
        .accept_native_mna_driven_event_v1(&mut p, &a, &gb, &left, &right, &b, gm, pol, &NO)
        .unwrap();
    assert_eq!(e.as_slice(), &[3., -6.]);
    assert_eq!(
        r.acceptance
            .acceptance
            .physical
            .physical
            .resistor_absorbed_w,
        18.
    );
    j.snapshot().unwrap().work_spent - w
}
fn run(cap: Option<u128>, short: Option<u128>, scale: bool, cost: u128) -> u128 {
    let (c, mut p) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(cap.unwrap_or(W)), &NO).unwrap();
    let (gm, pol) = policy();
    fixture!(j, a, left, right, again, ga, gb);
    let (mut ts, mut ms) = (
        vec![0., 1., 1., 2., 2., 3., 4., 4.],
        vec![0, 1, 3, 1, 3, 1, 2, 3],
    );
    if scale {
        while ts.len() < 100_000 {
            ts.push(*ts.last().unwrap() + 1.);
            ms.push(1);
        }
    }
    let t = j.import_f64(&ts, &NO).unwrap().0;
    let m = j.import_u64(&ms, &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_schedule_v2(p.timed_mut(), &t, &m, &NO)
        .unwrap();
    let rows = [
        Row {
            schedule_ordinal: 2,
            right_program: &right,
        },
        Row {
            schedule_ordinal: 4,
            right_program: &left,
        },
        Row {
            schedule_ordinal: 7,
            right_program: &again,
        },
    ];
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let allocations = c.snapshot().unwrap().accepted_allocations;
    let (roster, r) = j
        .bind_native_mna_driven_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &NO)
        .unwrap();
    assert_eq!(r.descriptor, roster.descriptor());
    assert_eq!(r.descriptor.schedule, plan.descriptor());
    assert_eq!(r.descriptor.initial_program, left.descriptor());
    assert_eq!(r.descriptor.row_count, 3);
    assert_eq!(
        r.descriptor.borrowed_row_bytes,
        3 * size_of::<Row>() as u128
    );
    fixed(r.metadata, 64);
    let mut actions = Vec::new();
    for &tag in &ms {
        actions.push(16);
        if tag == 3 {
            actions.push(64);
        }
    }
    let total = 16 * ms.len() as u128 + 192;
    exact(r.scan, model_work(total, &actions));
    assert_eq!(r.scan.barriers, 1);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + total);
    assert_eq!(live(&c), b);
    assert_eq!(c.snapshot().unwrap().accepted_allocations, allocations);
    let (mut tr, initial) = j
        .start_native_mna_driven_timed_event_roster_v1(&mut p, &roster, &ga, gm, pol, &NO)
        .unwrap();
    selector(initial.selection, 0, 0., 0);
    assert_eq!(tr.active_program(), left.descriptor());
    ordinary(&j, &c, &mut p, &mut tr, &ga, 1, 1., 1);
    let before = j.snapshot().unwrap().work_spent;
    let paid = event(
        &j,
        &c,
        &mut p,
        &mut tr,
        &gb,
        2,
        1.,
        0,
        right.descriptor(),
        2,
        short,
    );
    if short.is_some() {
        return before;
    }
    assert_eq!(paid, cost + 16 + 128);
    assert_eq!(tr.current_descriptor().state.lineage_id, 3);
    if scale {
        assert_eq!(tr.schedule_descriptor().count, 100_000);
        assert_eq!(tr.current_descriptor().state.step_index, 2);
        return before;
    }
    ordinary(&j, &c, &mut p, &mut tr, &gb, 3, 2., 1);
    event(
        &j,
        &c,
        &mut p,
        &mut tr,
        &ga,
        4,
        2.,
        1,
        left.descriptor(),
        1,
        None,
    );
    ordinary(&j, &c, &mut p, &mut tr, &ga, 5, 3., 1);
    ordinary(&j, &c, &mut p, &mut tr, &ga, 6, 4., 2);
    event(
        &j,
        &c,
        &mut p,
        &mut tr,
        &ga,
        7,
        4.,
        2,
        again.descriptor(),
        2,
        None,
    );
    assert_ne!(
        left.descriptor().drive_owner_ids,
        again.descriptor().drive_owner_ids
    );
    assert_eq!(tr.active_program(), again.descriptor());
    let w = j.snapshot().unwrap().work_spent;
    let b = live(&c);
    for _ in 0..2 {
        let r = j
            .pull_native_mna_driven_timed_event_roster_v1(&mut p, &mut tr, None, gm, pol, &NO)
            .unwrap();
        assert!(r.selection.is_none());
        assert!(matches!(r.outcome, TP::Finished { last_step_index: 7 }));
    }
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(&c), b);
    before
}
#[test]
fn n5a3b1_r_sparse_actual_binary_lookup_fees_and_one_short() {
    let cost = direct_event_cost();
    let w = run(None, None, false, cost);
    for cap in [63, 127] {
        run(Some(w + 16 + cap), Some(cap), false, cost);
    }
}
#[test]
fn n5a3b1_r_100k_schedule_three_sparse_rows_first_event_only() {
    run(None, None, true, direct_event_cost());
}
#[test]
fn n5a3b1_r_exact_new_metadata_quote() {
    let q = quote_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
    )
    .unwrap();
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(
        create_native_mna_driven_timed_event_roster_context_v1(
            ResourceRequestV1::ExplicitV1(lim(W)),
            s,
            &NO
        )
        .is_ok()
    );
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_driven_timed_event_roster_context_v1(ResourceRequestV1::ExplicitV1(lim(W)),s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
#[test]
fn n5a3b1_r_actual_sparse_bind_bad_prefix_and_empty_schedule() {
    let (c, mut p) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    fixture!(j, a, left, right, again, _ga, _gb);
    let t = j.import_f64(&[0., 1., 1., 2., 2.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1, 3], &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_schedule_v2(p.timed_mut(), &t, &m, &NO)
        .unwrap();
    for lane in 0..5 {
        let rows = match lane {
            0 => vec![],
            1 => vec![Row {
                schedule_ordinal: 3,
                right_program: &right,
            }],
            2 => vec![Row {
                schedule_ordinal: 2,
                right_program: &right,
            }],
            3 => vec![
                Row {
                    schedule_ordinal: 2,
                    right_program: &right,
                },
                Row {
                    schedule_ordinal: 4,
                    right_program: &left,
                },
                Row {
                    schedule_ordinal: 5,
                    right_program: &again,
                },
            ],
            _ => vec![
                Row {
                    schedule_ordinal: 2,
                    right_program: &left,
                },
                Row {
                    schedule_ordinal: 4,
                    right_program: &again,
                },
            ],
        };
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        let e =
            fail(j.bind_native_mna_driven_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &NO));
        let (code, ordinal, index, raw, sch, rows_checked, actions) = match lane {
            0 => (
                Code::MissingRow,
                Some(2),
                Some(0),
                None,
                2,
                0,
                vec![16, 16, 16],
            ),
            1 => (
                Code::MisalignedRow,
                Some(2),
                Some(0),
                Some(3),
                2,
                0,
                vec![16, 16, 16, 64],
            ),
            2 => (
                Code::MissingRow,
                Some(4),
                Some(1),
                None,
                4,
                1,
                vec![16, 16, 16, 64, 16, 16],
            ),
            3 => (
                Code::ExtraRow,
                None,
                Some(2),
                None,
                5,
                2,
                vec![16, 16, 16, 64, 16, 16, 64],
            ),
            _ => (
                Code::SameProgram,
                Some(2),
                Some(0),
                Some(2),
                2,
                0,
                vec![16, 16, 16, 64],
            ),
        };
        assert_eq!(e.stage, Stage::RowScan);
        assert_eq!(e.cause, Cause::Input { code });
        assert_eq!(
            (
                e.schedule_ordinal,
                e.row_index,
                e.actual_row_ordinal,
                e.schedule_rows_validated,
                e.roster_rows_validated
            ),
            (ordinal, index, raw, sch, rows_checked)
        );
        fixed(e.metadata.unwrap(), 64);
        let a = e.active_work.unwrap();
        exact(a, model_work(80 + 64 * rows.len() as u128, &actions));
        assert_eq!(j.snapshot().unwrap().work_spent - w, 64 + a.prepaid);
        assert_eq!(live(&c), b);
    }
    let t0 = j.import_f64(&[0.], &NO).unwrap().0;
    let m0 = j.import_u64(&[0], &NO).unwrap().0;
    let (p0, _) = j
        .bind_native_mna_driven_schedule_v2(p.timed_mut(), &t0, &m0, &NO)
        .unwrap();
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let (_, r) = j
        .bind_native_mna_driven_timed_event_roster_v1(&p, &p0, &a, &left, &[], &NO)
        .unwrap();
    assert_eq!(
        (r.descriptor.row_count, r.descriptor.borrowed_row_bytes),
        (0, 0)
    );
    fixed(r.metadata, 64);
    fixed(r.scan, 16);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 80);
    assert_eq!(live(&c), b);
}
#[test]
fn n5a3b1_r_same_three_pins_cross_schema_not_distinct_generation() {
    let (c, mut p) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    fixture!(j, a, _left, _right, _again, _ga, _gb);
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let t = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let (p1, _) = j
        .bind_native_mna_drive_program_v1(&a, &o, &t, &v, &NO)
        .unwrap();
    let (p2, _) = j
        .bind_native_mna_drive_program_v2(&a, &o, &t, &v, &NO)
        .unwrap();
    assert_eq!(
        p1.descriptor().drive_owner_ids,
        p2.descriptor().drive_owner_ids
    );
    assert_ne!(p1.descriptor(), p2.descriptor());
    let st = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let sm = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_schedule_v2(p.timed_mut(), &st, &sm, &NO)
        .unwrap();
    let rows = [Row {
        schedule_ordinal: 2,
        right_program: &p2,
    }];
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let e = fail(j.bind_native_mna_driven_timed_event_roster_v1(&p, &plan, &a, &p1, &rows, &NO));
    assert_eq!(e.stage, Stage::RowScan);
    assert_eq!(
        e.cause,
        Cause::Input {
            code: Code::SameProgram
        }
    );
    assert_eq!(e.schedule_ordinal, Some(2));
    assert_eq!(e.row_index, Some(0));
    assert_eq!(e.actual_row_ordinal, Some(2));
    assert_eq!(e.active_work.unwrap().authorized, 112);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 176);
    assert_eq!(live(&c), b);
}
#[test]
fn n5a3b1_r_foreign_matching_structure_and_right_program_real_pins() {
    let (c, mut p) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(lim(W), &NO).unwrap();
    fixture!(j, a, left, _right, _again, _ga, _gb);
    let (d, _permit) = create_native_mna_driven_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(lim(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let other = d.open_job(lim(W), &NO).unwrap();
    fixture!(
        other,
        foreign,
        foreign_left,
        _foreign_right,
        _foreign_again,
        _fa,
        _fb
    );
    assert_eq!(a.receipt(), foreign.receipt());
    assert_eq!(left.descriptor(), foreign_left.descriptor());
    assert!(!std::ptr::eq(
        a.source_records().as_slice(),
        foreign.source_records().as_slice()
    ));
    let t = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let (plan, _) = j
        .bind_native_mna_driven_schedule_v2(p.timed_mut(), &t, &m, &NO)
        .unwrap();
    let rows = [Row {
        schedule_ordinal: 2,
        right_program: &foreign_left,
    }];
    let b = live(&c);
    let w = j.snapshot().unwrap().work_spent;
    let fb = live(&d);
    let fw = other.snapshot().unwrap().work_spent;
    let e = fail(
        j.bind_native_mna_driven_timed_event_roster_v1(&p, &plan, &foreign, &left, &rows, &NO),
    );
    assert_eq!(e.stage, Stage::Bind);
    assert!(
        matches!(e.cause,Cause::Schedule{error}if error.stage==NativeMnaDrivenScheduleStageV1::Bind&&matches!(error.cause,NativeMnaDrivenScheduleCauseV1::Input{code:NativeMnaDrivenScheduleCodeV1::ForeignContext,..}))
    );
    assert_eq!(e.metadata, None);
    assert_eq!(e.active_work, None);
    assert_eq!(j.snapshot().unwrap().work_spent, w);
    assert_eq!(live(&c), b);
    let e = fail(j.bind_native_mna_driven_timed_event_roster_v1(&p, &plan, &a, &left, &rows, &NO));
    assert_eq!(e.stage, Stage::RowScan);
    assert!(
        matches!(e.cause,Cause::Drive{error}if error.stage==NativeMnaDriveStageV1::Bind&&matches!(error.cause,NativeMnaDriveCauseV1::Input{code:NativeMnaDriveCodeV1::ForeignContext,..}))
    );
    assert_eq!((e.schedule_rows_validated, e.roster_rows_validated), (2, 0));
    assert_eq!(e.active_work.unwrap().authorized, 112);
    assert_eq!(j.snapshot().unwrap().work_spent - w, 176);
    assert_eq!(live(&c), b);
    assert_eq!(other.snapshot().unwrap().work_spent, fw);
    assert_eq!(live(&d), fb);
}
