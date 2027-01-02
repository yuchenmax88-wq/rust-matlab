//! Independent exact dyadic general sparse adaptive BE controller V preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type View = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
type Stage = NativeMnaAdaptiveBeControllerStageV1;
type Cause = NativeMnaGeneralAdaptiveBeControllerCauseV1;
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type CP = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
type CR = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
type Counts = NativeMnaAdaptiveBeControllerCountersV1;
type LP = NativeMnaGeneralLinearPolicyV1;
type Tol = NativeMnaAdaptiveBeToleranceV1;
fn limits(big: bool) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: if big { 2 << 30 } else { 128 << 20 },
        work_credits: if big {
            1_000_000_000_000
        } else {
            1_000_000_000
        },
        payload_bytes: if big { 512 << 20 } else { 32 << 20 },
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 512,
        reservations: 256,
        pins: 512,
        metadata_bytes: 8_000_000,
    }
}
fn policy() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-12,
            absolute_v: 1e-12,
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
fn linear(cap: u64, cert: bool) -> LP {
    let correction = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: if cert {
            NativeCscLuProfileV1::CertifiedPivots
        } else {
            NativeCscLuProfileV1::OrdinaryF64
        },
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    LP {
        correction,
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
        terminal: NativeCscLuPolicyV1 {
            profile: NativeCscLuProfileV1::CertifiedPivots,
            ..correction
        },
    }
}
fn tol(v: f64, a: f64) -> Tol {
    Tol {
        absolute_v: v,
        absolute_a: a,
        relative: 0.,
    }
}
struct Deck {
    nodes: u64,
    tags: Vec<u64>,
    params: Vec<f64>,
    drive: u64,
    knots: Vec<f64>,
    table: Vec<f64>,
    guess: Vec<f64>,
}
impl Deck {
    fn new(nodes: u64) -> Self {
        Self {
            nodes,
            tags: Vec::new(),
            params: Vec::new(),
            drive: 0,
            knots: Vec::new(),
            table: Vec::new(),
            guess: Vec::new(),
        }
    }
    fn add(&mut self, t: [u64; 5], p: &[f64]) {
        self.tags.extend(t);
        self.params.extend(p);
    }
    fn cell(&mut self, b: u64, c: u64, rail: u64) {
        let n = self.nodes;
        self.add([10, b, n, X, X], &[1.]);
        self.add([10, c, n, X, X], &[1.]);
        self.add([3, b, n, c, n], &[2.]);
        self.add([3, c, n, b, n], &[1.]);
        self.add([3, b, n, rail, n], &[-3.]);
        self.add([3, c, n, rail, n], &[-2.]);
    }
    fn rl(m: u64) -> Self {
        let rail = 2 * m;
        let n = rail + 1;
        let mut d = Self::new(n);
        for i in 0..m {
            d.cell(2 * i, 2 * i + 1, rail);
        }
        d.drive = (d.tags.len() / 5) as u64;
        d.add([1, rail, n, X, X], &[1.]);
        d.add([0, rail, n, X, X], &[1.]);
        d.add([5, rail, n, X, X], &[1., 1.]);
        d.knots = vec![0., 0.5, 1., 2.];
        d.table = vec![1., 5., 1., 1.];
        d.guess = vec![1.; n as usize];
        d.guess.extend([-2., 1.]);
        d
    }
}
fn same_live(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.committed_bytes,
            a.pending_bytes
        ),
        (
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.committed_bytes,
            b.pending_bytes
        )
    );
}
fn cp(lp: LP, h: f64, end: f64, a: f64) -> CP {
    CP {
        minimum_h: 0.125,
        initial_h: h,
        maximum_h: 0.5,
        end_time: end,
        max_total_attempts: 4,
        max_consecutive_rejections: 2,
        linear: lp,
        nonlinear: policy(),
        tolerance: tol(1., a),
    }
}
fn counts(issued: u64, accepted: u64, rejected: u64, consecutive_rejections: u64) -> Counts {
    Counts {
        issued,
        completed: issued,
        accepted,
        rejected,
        consecutive_rejections,
    }
}
// [time,h,rail voltage,source branch current,inductor current,hVI,dE,BE damping]
// independently derived exact Fraction reference.py, not product solver.
const EXPECT: [[[f64; 8]; 3]; 4] = [
    [
        [0.5, 0.5, 5., -8.5, 3.5, 8.75, 5.625, 3.125],
        [0.25, 0.25, 3., -4.75, 1.75, 1.3125, 1.03125, 0.28125],
        [0.5, 0.25, 5., -8., 3., 3.75, 2.96875, 0.78125],
    ],
    [
        [0.25, 0.25, 3., -4.75, 1.75, 1.3125, 1.03125, 0.28125],
        [0.125, 0.125, 2., -3.25, 1.25, 0.3125, 0.28125, 0.03125],
        [
            0.25, 0.125, 3., -4.625, 1.625, 0.609375, 0.5390625, 0.0703125,
        ],
    ],
    [
        [0.5, 0.25, 5., -7.875, 2.875, 3.59375, 2.8125, 0.78125],
        [0.375, 0.125, 4., -6.125, 2.125, 1.0625, 0.9375, 0.125],
        [0.5, 0.125, 5., -7.75, 2.75, 1.71875, 1.5234375, 0.1953125],
    ],
    [
        [1., 0.5, 1., -4.25, 3.25, 1.625, 1.5, 0.125],
        [0.75, 0.25, 3., -6.5, 3.5, 2.625, 2.34375, 0.28125],
        [1., 0.25, 1., -4.75, 3.75, 0.9375, 0.90625, 0.03125],
    ],
];
fn values(s: &NativeMnaDrivenAcceptedStateV1<'_>, nodes: u64, e: [f64; 8]) {
    assert_eq!(s.as_slice().len(), nodes as usize + 2);
    assert!(
        s.as_slice()[..nodes as usize]
            .iter()
            .all(|v| v.to_bits() == e[2].to_bits())
    );
    assert_eq!(&s.as_slice()[nodes as usize..], &e[3..5]);
    assert_eq!(s.descriptor().state.time_bits, e[0].to_bits());
}
fn check_trial(
    r: &View,
    m: u64,
    which: usize,
    (prev, first, prev_step): (u64, u64, u64),
    lp: LP,
    atol: f64,
    accepted: bool,
) {
    let n = 2 * m + 3;
    let nodes = n - 2;
    let z = 6 * m + 6;
    assert_eq!(r.linear, lp);
    assert_eq!(r.common.checked_coordinates, n);
    assert_eq!(r.common.preflight.unwrap().authorized, 64);
    assert_eq!(r.common.comparison.unwrap().authorized, u128::from(n) * 64);
    assert_eq!(
        r.common.publication.map(|w| w.authorized),
        if accepted { Some(64) } else { None }
    );
    for i in 0..3 {
        let s = r.common.steps[i].unwrap();
        let p = r.proofs[i].unwrap();
        let e = EXPECT[which][i];
        let v = e[2];
        let j = e[4];
        assert_eq!(s.lineage_id, first + i as u64);
        assert_eq!(
            s.predecessor_lineage_id,
            if i == 2 { first + 1 } else { prev }
        );
        assert_eq!(p.previous_lineage_id, s.predecessor_lineage_id);
        assert_eq!(s.step_index, prev_step + if i == 2 { 2 } else { 1 });
        assert_eq!(s.time_bits, e[0].to_bits());
        assert_eq!(s.h_bits, e[1].to_bits());
        let (a, b) = if e[0] == 0.5 {
            (1, 1)
        } else if e[0] == 1. {
            (2, 2)
        } else if e[0] < 0.5 {
            (0, 1)
        } else {
            (1, 2)
        };
        assert_eq!((s.lower_knot_index, s.upper_knot_index), (a, b));
        assert_eq!(
            s.sample_kind,
            if a == b {
                NativeMnaAdaptiveBeSampleKindV1::Exact
            } else {
                NativeMnaAdaptiveBeSampleKindV1::Interpolated
            }
        );
        assert!(matches!(
            p.gauge,
            NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
        ));
        assert_eq!(p.open_devices, 0);
        assert_eq!(p.checked_nodes, nodes);
        assert_eq!(p.canonical.matrix.nnz, z);
        assert_eq!(p.terminal_factor.source, p.canonical.matrix);
        assert_eq!(p.terminal_factor.policy, lp.terminal);
        assert_eq!(
            p.terminal_factor.rank,
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
        );
        assert!(p.factor_prepaid > 0 && p.solve_prepaid > 0);
        assert!(
            p.terminal_factor_work.prepaid >= p.terminal_factor_work.authorized
                && p.terminal_factor_work.authorized > 0
        );
        let phys = s.physical;
        let res = (2 * m + 1) as f64 * v * v;
        assert_eq!(phys.resistor_absorbed_w, res);
        assert_eq!(phys.source_delivered_w, res + v * j);
        assert_eq!(phys.inductor_absorbed_w, v * j);
        assert_eq!(phys.inductor_stored_j, j * j / 2.);
        assert_eq!(phys.power_balance_w, 0.);
        assert!(
            phys.max_kcl_relative <= 64. * f64::EPSILON
                && phys.max_storage_relative <= 64. * f64::EPSILON
                && phys.max_voltage_source_relative <= 64. * f64::EPSILON
        );
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(en)) = phys.energy else {
            panic!("actual BE")
        };
        assert_eq!(en.source_work_j - en.resistor_work_j, e[5]);
        assert_eq!(en.inductor_change_j, e[6]);
        assert_eq!(en.inductor_be_damping_j, e[7]);
        assert_eq!(en.energy_balance_j, 0.);
    }
    let w = r.common.worst.unwrap();
    assert_eq!(w.index, nodes);
    assert_eq!(w.unit, NativeMnaAdaptiveBeUnitV1::Ampere);
    assert_eq!(w.coarse_bits, EXPECT[which][0][3].to_bits());
    assert_eq!(w.fine_bits, EXPECT[which][2][3].to_bits());
    assert_eq!(
        w.difference_upper_bits,
        (if which == 0 || which == 3 {
            0.5f64
        } else {
            0.125f64
        })
        .to_bits()
    );
    assert_eq!(w.threshold_lower_bits, atol.to_bits());
}
fn noop(r: &CR, status: Status, c: Counts) {
    assert_eq!(r.status, status);
    assert_eq!(r.counters, c);
    assert!(r.knot.is_none() && r.plan.is_none() && r.trial.is_none() && r.decision.is_none());
    assert_eq!(r.candidates, [None; 3]);
    assert!(r.cap_time_bits.is_none() && r.nominal_target_bits.is_none());
}
#[inline(never)]
fn trajectory(m: u64, growth: bool) {
    let d = Deck::rl(m);
    let big = m > 1;
    let l = limits(big);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let tags = j.import_u64(&d.tags, &NO).unwrap().0;
    let params = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j
        .bind_native_mna_source_v3(d.nodes, &tags, &params, &NO)
        .unwrap();
    let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[d.drive], &NO).unwrap().0;
    let knots = j.import_f64(&d.knots, &NO).unwrap().0;
    let table = j.import_f64(&d.table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&shape, &ord, &knots, &table, &NO)
        .unwrap()
        .0;
    let guess = j.import_f64(&d.guess, &NO).unwrap().0;
    let n = d.guess.len() as u64;
    let lp = linear(if big { 8 * m + 32 } else { n * n }, false);
    let (initial, ir) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &shape,
            &guess,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(initial.as_slice(), d.guess);
    assert_eq!(ir.terminal_factor.descriptor.source.nnz, 6 * m + 5);
    let init = initial.descriptor();
    let p = cp(
        lp,
        if growth { 0.25 } else { 0.5 },
        if growth { 1. } else { 0.5 },
        if growth { 0.5 } else { 0.25 },
    );
    let (mut c, w) = j
        .begin_native_mna_general_adaptive_be_controller_v1(
            &mut permit,
            &shape,
            &pr,
            initial,
            p,
            &NO,
        )
        .unwrap();
    assert_eq!(w.authorized, 128);
    assert_eq!(c.status(), Status::Ready);
    assert_eq!(c.current().descriptor(), init);
    assert!(c.older().is_none());
    assert_eq!(c.counters(), Counts::default());
    for step in 0..3 {
        let which = if growth { step + 1 } else { step };
        let accepted = growth || step > 0;
        let previous = c.current().descriptor();
        let old = c.older().map(|x| x.descriptor());
        let before = ctx.snapshot().unwrap();
        let r = j
            .advance_native_mna_general_adaptive_be_controller_v1(
                &mut permit,
                &shape,
                &pr,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(r.status, c.status());
        assert_eq!(r.counters, c.counters());
        assert_eq!(
            r.outcome,
            Some(if accepted {
                Outcome::Accepted
            } else {
                Outcome::Rejected
            })
        );
        assert_eq!(
            r.status,
            if step == 2 {
                Status::Finished
            } else {
                Status::Ready
            }
        );
        let k = r.knot.unwrap();
        assert_eq!(k.program, pr.descriptor());
        assert_eq!(k.query_time_bits, previous.state.time_bits);
        let cap = if growth && step == 2 { 1f64 } else { 0.5 };
        assert_eq!(r.cap_time_bits, Some(cap.to_bits()));
        assert_eq!(k.next.unwrap().time_bits, cap.to_bits());
        assert_eq!(r.plan.unwrap().authorized, 64);
        assert_eq!(r.decision.unwrap().authorized, 64);
        let grid = r.candidates[0].unwrap();
        assert_eq!(grid.work.authorized, 32);
        assert_eq!(grid.target_bits, EXPECT[which][0][0].to_bits());
        assert_eq!(r.nominal_target_bits, Some(grid.target_bits));
        assert!(grid.code.is_none());
        assert!(r.candidates[1..].iter().all(Option::is_none));
        let tr = r.trial.as_ref().unwrap();
        assert_eq!(tr.common.grid, grid.grid);
        check_trial(
            tr,
            m,
            which,
            (
                previous.state.lineage_id,
                2 + 3 * step as u64,
                previous.state.step_index,
            ),
            lp,
            p.tolerance.absolute_a,
            accepted,
        );
        if accepted {
            let mid = c.older().unwrap();
            values(mid, d.nodes, EXPECT[which][1]);
            values(c.current(), d.nodes, EXPECT[which][2]);
            assert_eq!(
                mid.descriptor().state.lineage_id,
                tr.common.steps[1].unwrap().lineage_id
            );
            assert_eq!(
                mid.values().owner_id(),
                tr.common.steps[1].unwrap().x_owner_id
            );
            assert_eq!(
                c.current().descriptor().state.lineage_id,
                tr.common.steps[2].unwrap().lineage_id
            );
            assert_eq!(
                c.current().values().owner_id(),
                tr.common.steps[2].unwrap().x_owner_id
            );
            assert_eq!(
                c.current().descriptor().state.predecessor_lineage_id,
                Some(mid.descriptor().state.lineage_id)
            );
        } else {
            assert_eq!(c.current().descriptor(), previous);
            assert_eq!(c.older().map(|x| x.descriptor()), old);
            same_live(before, ctx.snapshot().unwrap());
        }
        assert_eq!(c.next_h(), if growth { 0.5 } else { 0.25 });
        let expected = if growth {
            counts(step as u64 + 1, step as u64 + 1, 0, 0)
        } else {
            counts(step as u64 + 1, step as u64, 1, u64::from(step == 0))
        };
        assert_eq!(c.counters(), expected);
        if big {
            let after = ctx.snapshot().unwrap();
            println!(
                "N6b2-scale pull={} status={:?} outcome={:?} counters={:?} checked={} compare={:?} worst={:?} cap_bits={:?} current_lineage={} older_lineage={:?} ledger_delta={} peak_resident={} proof_nnz={:?} proof_pivots={:?} proof_fills={:?}",
                step + 1,
                c.status(),
                r.outcome,
                c.counters(),
                tr.common.checked_coordinates,
                tr.common.comparison,
                tr.common.worst,
                r.cap_time_bits,
                c.current().descriptor().state.lineage_id,
                c.older().map(|x| x.descriptor().state.lineage_id),
                after.work_spent - before.work_spent,
                after.peak_resident_bytes,
                tr.proofs.map(|q| q.unwrap().canonical.matrix.nnz),
                tr.proofs.map(|q| q.unwrap().terminal_factor.pivots),
                tr.proofs
                    .map(|q| q.unwrap().terminal_factor.fill_insertions)
            );
        }
    }
    let prior = ctx.snapshot().unwrap();
    let last = c.current().descriptor();
    let old = c.older().unwrap().descriptor();
    let counts = c.counters();
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &shape, &pr, &mut c, &NO)
        .unwrap();
    noop(&r, Status::Finished, counts);
    assert_eq!(r.outcome, Some(Outcome::Finished));
    assert_eq!(c.current().descriptor(), last);
    assert_eq!(c.older().unwrap().descriptor(), old);
    assert_eq!(ctx.snapshot().unwrap().work_spent, prior.work_spent);
    same_live(prior, ctx.snapshot().unwrap());
    if big {
        println!(
            "N6b2-scale authenticated terminal no-op status={:?} actual_unknowns={} actual_devices={} zero_work=true",
            c.status(),
            init.state.source.unknowns,
            init.state.source.devices
        );
    }
}
#[test]
fn exact_reject_then_two_accepts() {
    trajectory(1, false);
}
#[test]
fn exact_growth_quarter_and_knot_cap_then_equality() {
    trajectory(1, true);
}
#[test]
#[ignore = "mandatory actual all three pulls, 100001 unknowns, 9 native lower solves"]
fn actual_general_controller_100001_finished() {
    trajectory(49999, false);
}
#[inline(never)]
fn stop_case(
    min: f64,
    end: f64,
    (max_attempt, max_reject): (u64, u64),
    a: f64,
    expected: Status,
    trial: bool,
    accept: bool,
) {
    let d = Deck::rl(1);
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let tags = j.import_u64(&d.tags, &NO).unwrap().0;
    let params = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j
        .bind_native_mna_source_v3(d.nodes, &tags, &params, &NO)
        .unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[d.drive], &NO).unwrap().0;
    let ts = j.import_f64(&d.knots, &NO).unwrap().0;
    let v = j.import_f64(&d.table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&d.guess, &NO).unwrap().0;
    let lp = linear(25, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let old = i.descriptor();
    let mut p = cp(lp, 0.5, end, a);
    p.minimum_h = min;
    p.max_total_attempts = max_attempt;
    p.max_consecutive_rejections = max_reject;
    let (mut c, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, i, p, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap();
    assert_eq!(c.status(), expected);
    assert_eq!(r.status, expected);
    assert_eq!(r.plan.unwrap().authorized, 64);
    assert!(r.knot.is_some());
    if trial {
        assert_eq!(r.candidates[0].unwrap().work.authorized, 32);
        assert_eq!(r.decision.unwrap().authorized, 64);
        assert_eq!(
            r.outcome,
            Some(if accept {
                Outcome::Accepted
            } else {
                Outcome::Rejected
            })
        );
        check_trial(r.trial.as_ref().unwrap(), 1, 0, (1, 2, 0), lp, a, accept);
        assert_eq!(
            c.counters(),
            counts(1, u64::from(accept), u64::from(!accept), u64::from(!accept))
        );
    } else {
        assert!(r.trial.is_none() && r.decision.is_none());
        assert_eq!(r.candidates, [None; 3]);
        assert_eq!(r.outcome, Some(Outcome::Stopped(Code::MinStep)));
        assert_eq!(c.counters(), Counts::default());
    }
    if !accept {
        assert_eq!(c.current().descriptor(), old);
        assert!(c.older().is_none());
        same_live(before, ctx.snapshot().unwrap());
    }
    let prior = ctx.snapshot().unwrap();
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap();
    noop(&r, expected, c.counters());
    assert_eq!(ctx.snapshot().unwrap().work_spent, prior.work_spent);
    same_live(prior, ctx.snapshot().unwrap());
}
#[test]
fn actual_stop_precedence_and_paid_no_trial() {
    stop_case(
        0.5,
        0.5,
        (1, 1),
        0.25,
        Status::Stopped(Code::MinStep),
        true,
        false,
    );
    stop_case(
        0.125,
        0.5,
        (1, 1),
        0.25,
        Status::Stopped(Code::RejectLimit),
        true,
        false,
    );
    stop_case(
        0.125,
        0.5,
        (1, 2),
        0.25,
        Status::Stopped(Code::AttemptLimit),
        true,
        false,
    );
    stop_case(0.125, 0.5, (1, 1), 0.5, Status::Finished, true, true);
    stop_case(
        0.125,
        0.0625,
        (4, 2),
        0.25,
        Status::Stopped(Code::MinStep),
        false,
        false,
    );
}
#[test]
fn actual_event_right_open_and_authentication() {
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let tags = j
        .import_u64(&[10, 0, 1, X, X, 0, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &tags, &params, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let tl = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &tl, &vl, &NO)
        .unwrap()
        .0;
    let tr = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vr = j.import_f64(&[-0., -0.], &NO).unwrap().0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &tr, &vr, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &s,
            &g,
            &left,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let (ev, _) = j
        .accept_native_mna_driven_general_event_v1(
            permit.adaptive_mut().general_mut(),
            &s,
            i.values(),
            &left,
            &right,
            &i,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let id = ev.descriptor();
    assert_eq!(id.state.lineage_id, 2);
    assert_eq!(id.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(ev.as_slice(), [0.]);
    let p = cp(lp, 0.5, 0.5, 1.);
    let before = ctx.snapshot().unwrap();
    let (ev, e) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &left, ev, p, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Bind);
    assert!(matches!(
        e.cause,
        Cause::Trial {
            error: NativeMnaGeneralAdaptiveBeTrialErrorV1 {
                cause: NativeMnaGeneralAdaptiveBeCauseV1::Bind { .. },
                ..
            }
        }
    ));
    assert_eq!(ev.descriptor(), id);
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    same_live(before, ctx.snapshot().unwrap());
    let cancel = AtomicBool::new(true);
    let (ev, e) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &right, ev, p, &cancel)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Entry);
    assert!(matches!(
        e.cause,
        Cause::Trial {
            error: NativeMnaGeneralAdaptiveBeTrialErrorV1 {
                cause: NativeMnaGeneralAdaptiveBeCauseV1::Ledger { .. },
                ..
            }
        }
    ));
    assert_eq!(ev.descriptor(), id);
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    same_live(before, ctx.snapshot().unwrap());
    let (mut c, w) = j
        .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &right, ev, p, &NO)
        .unwrap();
    assert_eq!(w.authorized, 128);
    let before = ctx.snapshot().unwrap();
    let err = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &left, &mut c, &NO)
        .unwrap_err();
    assert_eq!(err.stage, Stage::Bind);
    assert_eq!(c.status(), Status::Ready);
    assert_eq!(c.current().descriptor(), id);
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    same_live(before, ctx.snapshot().unwrap());
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &right, &mut c, &NO)
        .unwrap();
    assert_eq!(r.outcome, Some(Outcome::Accepted));
    assert_eq!(c.status(), Status::Finished);
    let a = r.trial.unwrap();
    assert_eq!(a.common.checked_coordinates, 1);
    assert_eq!(a.common.worst.unwrap().difference_upper_bits, 0);
    for (j, q) in a.proofs.iter().enumerate() {
        let q = q.unwrap();
        assert_eq!(q.open_devices, 1);
        assert_eq!(q.canonical.matrix.nnz, 1);
        assert_eq!(
            q.terminal_factor.rank,
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: 1 }
        );
        assert_eq!(q.previous_lineage_id, if j == 2 { 4 } else { 2 });
    }
    assert_eq!(c.current().descriptor().state.lineage_id, 5);
    assert_eq!(c.older().unwrap().descriptor().state.lineage_id, 4);
    assert_eq!(c.current().as_slice(), [0.]);
    let (final_state, older) = c.into_states();
    assert_eq!(
        final_state.descriptor().state.predecessor_lineage_id,
        Some(older.unwrap().descriptor().state.lineage_id)
    );
}
#[test]
fn actual_start_validation_and_nested_lower_failures() {
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let tags = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let params = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &tags, &params, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 0.5], &NO).unwrap().0;
    let v = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1, false);
    let (mut i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let id = i.descriptor();
    for (p, code) in [
        (
            CP {
                minimum_h: -0.,
                ..cp(lp, 0.5, 0.5, 1.)
            },
            Code::InvalidStepBounds,
        ),
        (
            CP {
                end_time: 0.,
                ..cp(lp, 0.5, 0.5, 1.)
            },
            Code::InvalidEnd,
        ),
        (
            CP {
                end_time: 1.,
                ..cp(lp, 0.5, 0.5, 1.)
            },
            Code::ProgramExterior,
        ),
        (
            CP {
                max_total_attempts: 0,
                ..cp(lp, 0.5, 0.5, 1.)
            },
            Code::InvalidAttemptLimits,
        ),
        (
            CP {
                tolerance: tol(1., -0.),
                ..cp(lp, 0.5, 0.5, 1.)
            },
            Code::InvalidTolerance,
        ),
    ] {
        let before = ctx.snapshot().unwrap();
        let (v, e) = j
            .begin_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, i, p, &NO)
            .unwrap_err();
        i = v;
        assert_eq!(e.stage, Stage::Start);
        assert!(matches!(e.cause,Cause::Input{code:c,..} if c==code));
        assert_eq!(e.active_work.unwrap().authorized, 128);
        assert_eq!(i.descriptor(), id);
        same_live(before, ctx.snapshot().unwrap());
    }
    let mut bad = lp;
    bad.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
    let (mut c, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &pr,
            i,
            cp(bad, 0.5, 0.5, 1.),
            &NO,
        )
        .unwrap();
    let e = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Trial);
    assert_eq!(c.status(), Status::Stopped(Code::LowerFailure));
    assert!(e.completed.trial.is_none());
    assert_eq!(c.counters().issued, 1);
    assert_eq!(c.counters().completed, 0);
    assert_eq!(c.current().descriptor(), id);
    let Cause::Trial { error } = e.cause else {
        panic!("nested trial")
    };
    assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Coarse);
    assert!(matches!(
        error.cause,
        NativeMnaGeneralAdaptiveBeCauseV1::Lower {
            error: NativeMnaDrivenGeneralAcceptanceErrorV1 {
                cause: NativeMnaDrivenGeneralAcceptanceCauseV1::Policy { .. },
                ..
            }
        }
    ));
    let (i, older) = c.into_states();
    assert!(older.is_none());
    let (mut c, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &pr,
            i,
            cp(lp, 0.5, 0.5, 1.),
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let err = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap_err();
    assert_eq!(err.stage, Stage::Trial);
    assert_eq!(c.status(), Status::Stopped(Code::LowerFailure));
    assert_eq!(c.current().descriptor(), id);
    same_live(before, ctx.snapshot().unwrap());
    assert!(matches!(
        err.cause,
        Cause::Trial {
            error: NativeMnaGeneralAdaptiveBeTrialErrorV1 {
                cause: NativeMnaGeneralAdaptiveBeCauseV1::Lower {
                    error: NativeMnaDrivenGeneralAcceptanceErrorV1 {
                        cause: NativeMnaDrivenGeneralAcceptanceCauseV1::Diagnostic {
                            cause: NativeMnaGeneralDiagnosticCauseV1::Floating,
                            ..
                        },
                        ..
                    }
                },
                ..
            }
        }
    ));
    let before = ctx.snapshot().unwrap();
    let r = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap();
    noop(&r, Status::Stopped(Code::LowerFailure), c.counters());
    assert_eq!(r.outcome, Some(Outcome::Stopped(Code::LowerFailure)));
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    same_live(before, ctx.snapshot().unwrap());
}
#[test]
fn actual_nested_correction_fill_failure() {
    let d = Deck::rl(1);
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let tags = j.import_u64(&d.tags, &NO).unwrap().0;
    let params = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j
        .bind_native_mna_source_v3(d.nodes, &tags, &params, &NO)
        .unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[d.drive], &NO).unwrap().0;
    let ts = j.import_f64(&d.knots, &NO).unwrap().0;
    let v = j.import_f64(&d.table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&d.guess, &NO).unwrap().0;
    let lp = linear(25, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.adaptive_mut().general_mut(),
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let id = i.descriptor();
    let mut bad = lp;
    bad.correction.fill_slots = 11;
    let (mut c, _) = j
        .begin_native_mna_general_adaptive_be_controller_v1(
            &mut permit,
            &s,
            &pr,
            i,
            cp(bad, 0.5, 0.5, 1.),
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j
        .advance_native_mna_general_adaptive_be_controller_v1(&mut permit, &s, &pr, &mut c, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Trial);
    assert_eq!(c.status(), Status::Stopped(Code::LowerFailure));
    assert_eq!(c.current().descriptor(), id);
    assert!(c.older().is_none());
    assert_eq!(c.counters().issued, 1);
    assert_eq!(c.counters().completed, 0);
    assert!(e.completed.trial.is_none() && e.completed.decision.is_none());
    same_live(before, ctx.snapshot().unwrap());
    let Cause::Trial { error } = e.cause else {
        panic!("actual nested trial")
    };
    assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Coarse);
    assert_eq!(error.completed.proofs, [None; 3]);
    assert!(matches!(
        error.cause,
        NativeMnaGeneralAdaptiveBeCauseV1::Lower {
            error: NativeMnaDrivenGeneralAcceptanceErrorV1 {
                cause: NativeMnaDrivenGeneralAcceptanceCauseV1::Direction {
                    progress: NativeMnaGeneralDirectionFailureV1 {
                        cause: NativeMnaGeneralDirectionCauseV1::Factor(_),
                        ..
                    },
                    ..
                },
                ..
            }
        }
    ));
}
