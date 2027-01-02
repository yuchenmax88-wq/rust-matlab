//! Independent exact dyadic general sparse adaptive BE trial V preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type View = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
type Stage = NativeMnaAdaptiveBeStageV1;
type Cause = NativeMnaGeneralAdaptiveBeCauseV1;
type LowerCause = NativeMnaDrivenGeneralAcceptanceCauseV1;
type Outcome<'j> = NativeMnaAdaptiveBeOutcomeV1<'j>;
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
    fn rc() -> Self {
        let mut d = Self::new(3);
        d.cell(0, 1, 2);
        d.add([0, 2, 3, X, X], &[1.]);
        d.add([4, 2, 3, X, X], &[2., 9.]);
        d.drive = (d.tags.len() / 5) as u64;
        d.add([2, 3, 2, X, X], &[0.]);
        d.knots = vec![0., 2.];
        d.table = vec![0., 0.];
        d.guess = vec![9., 9., 9., -9.];
        d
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
fn proof(r: &View, n: u64, z: u64, prev: u64, lp: LP, open: u64) {
    assert_eq!(r.linear, lp);
    assert_eq!(r.common.checked_coordinates, n);
    assert_eq!(r.common.preflight.unwrap().authorized, 64);
    assert_eq!(r.common.comparison.unwrap().authorized, u128::from(n) * 64);
    for i in 0..3 {
        let s = r.common.steps[i].unwrap();
        let p = r.proofs[i].unwrap();
        assert_eq!(p.previous_lineage_id, s.predecessor_lineage_id);
        assert_eq!(
            s.predecessor_lineage_id,
            if i == 2 {
                r.common.steps[1].unwrap().lineage_id
            } else {
                prev
            }
        );
        assert_eq!(
            s.lineage_id,
            r.common.steps[0].unwrap().lineage_id + i as u64
        );
        assert!(matches!(
            p.gauge,
            NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
        ));
        assert_eq!(p.open_devices, open);
        assert_eq!(p.canonical.matrix.nnz, z);
        assert_eq!(p.terminal_factor.source, p.canonical.matrix);
        assert_eq!(p.terminal_factor.policy, lp.terminal);
        assert_eq!(
            p.terminal_factor.rank,
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
        );
        assert!(
            p.terminal_factor_work.prepaid >= p.terminal_factor_work.authorized
                && p.terminal_factor_work.authorized > 0
        );
        assert!(p.gauge_work.prepaid >= p.gauge_work.authorized && p.gauge_work.authorized > 0);
        assert!(p.factor_prepaid > 0 && p.solve_prepaid > 0);
        assert_eq!(s.physical.power_balance_w, 0.);
        assert!(
            s.max_kcl_relative <= 64. * f64::EPSILON
                && s.max_voltage_source_relative <= 64. * f64::EPSILON
                && s.max_storage_relative <= 64. * f64::EPSILON
        );
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = s.physical.energy else {
            panic!("real BE")
        };
        assert_eq!(e.energy_balance_j, 0.);
    }
}
fn check_values(s: &NativeMnaDrivenAcceptedStateV1<'_>, nodes: u64, v: f64, branches: &[f64]) {
    let vals = s.as_slice();
    assert_eq!(vals.len(), nodes as usize + branches.len());
    for &x in &vals[..nodes as usize] {
        assert_eq!(x.to_bits(), v.to_bits());
    }
    assert_eq!(&vals[nodes as usize..], branches);
}
fn check_physics(p: NativeMnaPhysicalReceiptV1, m: u64, v: f64, j: f64, rc: bool, step: usize) {
    let rr = (2 * m + 1) as f64 * v * v;
    assert_eq!(p.resistor_absorbed_w, rr);
    let expected = if rc {
        (2 * m) as f64 * v * v
    } else {
        rr + v * j
    };
    assert_eq!(p.source_delivered_w, expected);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
        panic!("missing BE energy")
    };
    if rc {
        assert_eq!(p.capacitor_absorbed_w, -v * v);
        assert_eq!(p.capacitor_stored_j, v * v);
        assert_eq!(e.resistor_work_j - e.source_work_j, [40.5, 36., 16.][step]);
        assert_eq!(e.capacitor_change_j, [-60.75, -45., -20.][step]);
        assert_eq!(e.capacitor_be_damping_j, [20.25, 9., 4.][step]);
    } else {
        assert_eq!(p.inductor_absorbed_w, v * j);
        assert_eq!(p.inductor_stored_j, j * j / 2.);
        assert_eq!(
            e.source_work_j - e.resistor_work_j,
            [8.75, 1.3125, 3.75][step]
        );
        assert_eq!(e.inductor_change_j, [5.625, 1.03125, 2.96875][step]);
        assert_eq!(e.inductor_be_damping_j, [3.125, 0.28125, 0.78125][step]);
    }
}
#[inline(never)]
fn run(rc: bool, m: u64, cert: bool, t: Tol, accepted: bool) {
    let d = if rc { Deck::rc() } else { Deck::rl(m) };
    let big = m > 1;
    let l = limits(big);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let tags = job.import_u64(&d.tags, &NO).unwrap().0;
    let params = job.import_f64(&d.params, &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v3(d.nodes, &tags, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let drive = job.import_u64(&[d.drive], &NO).unwrap().0;
    let knots = job.import_f64(&d.knots, &NO).unwrap().0;
    let table = job.import_f64(&d.table, &NO).unwrap().0;
    let program = job
        .bind_native_mna_drive_program_v3(&shape, &drive, &knots, &table, &NO)
        .unwrap()
        .0;
    let guess = job.import_f64(&d.guess, &NO).unwrap().0;
    let n = d.guess.len() as u64;
    let lp = linear(if big { 8 * m + 32 } else { n * n }, cert);
    let (initial, ir) = job
        .accept_native_mna_driven_general_initial_v1(
            permit.general_mut(),
            &shape,
            &guess,
            &program,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(initial.as_slice(), d.guess);
    assert_eq!(
        ir.terminal_factor.descriptor.source.nnz,
        if rc { 9 } else { 6 * m + 5 }
    );
    let id = initial.descriptor();
    let before = ctx.snapshot().unwrap();
    let target = if rc { 2. } else { 0.5 };
    let (out, r) = job
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &shape,
            &program,
            &initial,
            target,
            lp,
            policy(),
            t,
            &NO,
        )
        .unwrap();
    assert_eq!(initial.descriptor(), id);
    assert_eq!(initial.as_slice(), d.guess);
    proof(&r, n, if rc { 10 } else { 6 * m + 6 }, 1, lp, 0);
    for i in 0..3 {
        let s = r.common.steps[i].unwrap();
        assert_eq!(
            s.time_bits,
            (if i == 1 { target / 2. } else { target }).to_bits()
        );
        assert_eq!(
            s.h_bits,
            (if i == 0 { target } else { target / 2. }).to_bits()
        );
        assert_eq!(s.step_index, if i == 2 { 2 } else { 1 });
        assert_eq!(
            s.sample_kind,
            if i == 1 {
                NativeMnaAdaptiveBeSampleKindV1::Interpolated
            } else {
                NativeMnaAdaptiveBeSampleKindV1::Exact
            }
        );
        assert_eq!(
            (s.lower_knot_index, s.upper_knot_index),
            if i == 1 { (0, 1) } else { (1, 1) }
        );
        check_physics(
            s.physical,
            m,
            if rc {
                [4.5, 6., 4.][i]
            } else {
                [5., 3., 5.][i]
            },
            [3.5, 1.75, 3.][i],
            rc,
            i,
        );
    }
    let w = r.common.worst.unwrap();
    assert_eq!(w.index, if rc { 0 } else { d.nodes });
    assert_eq!(
        w.unit,
        if rc {
            NativeMnaAdaptiveBeUnitV1::Voltage
        } else {
            NativeMnaAdaptiveBeUnitV1::Ampere
        }
    );
    assert_eq!(w.coarse_bits, (if rc { 4.5f64 } else { -8.5f64 }).to_bits());
    assert_eq!(w.fine_bits, (if rc { 4f64 } else { -8f64 }).to_bits());
    assert_eq!(w.difference_upper_bits, 0.5f64.to_bits());
    assert_eq!(
        w.threshold_lower_bits,
        (if rc { t.absolute_v } else { t.absolute_a }).to_bits()
    );
    match out {
        Outcome::Accepted {
            midpoint,
            final_state,
        } => {
            assert!(accepted);
            assert_eq!(r.common.publication.unwrap().authorized, 64);
            check_values(
                &midpoint,
                d.nodes,
                if rc { 6. } else { 3. },
                if rc { &[-6.] } else { &[-4.75, 1.75] },
            );
            check_values(
                &final_state,
                d.nodes,
                if rc { 4. } else { 5. },
                if rc { &[-4.] } else { &[-8., 3.] },
            );
            for (s, i) in [(&midpoint, 1), (&final_state, 2)] {
                let q = r.common.steps[i].unwrap();
                assert_eq!(s.descriptor().state.lineage_id, q.lineage_id);
                assert_eq!(s.values().owner_id(), q.x_owner_id);
            }
            drop((midpoint, final_state));
        }
        Outcome::Rejected => {
            assert!(!accepted);
            assert!(r.common.publication.is_none());
        }
    }
    same_live(before, ctx.snapshot().unwrap());
    if big {
        // Actual retained receipt evidence, printed only after every V assertion.
        let after = ctx.snapshot().unwrap();
        let source = id.state.source;
        let f = ir.terminal_factor.descriptor;
        println!(
            "N6b1-scale source nodes={} unknowns={} devices={} initial_nnz={} initial_pivots={} initial_fill={} initial_fill_cap={} initial_factor_capacity_bytes={:?} initial_rank={:?}",
            source.nodes,
            source.unknowns,
            source.devices,
            f.source.nnz,
            f.pivots,
            f.fill_insertions,
            f.policy.fill_slots,
            f.factor_capacity_bytes,
            f.rank
        );
        for (label, (summary, projection)) in ["coarse", "midpoint", "fine"]
            .into_iter()
            .zip(r.common.steps.iter().zip(r.proofs.iter()))
        {
            let q = summary.as_ref().unwrap();
            let p = projection.as_ref().unwrap();
            let f = &p.terminal_factor;
            let e = q.physical.energy.as_ref().unwrap();
            println!(
                "N6b1-scale {label} time_bits={:016x} h_bits={:016x} lineage={} predecessor={} canonical_nnz={} pivots={} fill={} fill_cap={} factor_capacity_bytes={:?} rank={:?} gauge={:?} open_devices={} checked_nodes={} gauge_work={:?} terminal_work={:?} correction_factor_prepaid={} correction_solve_prepaid={} physical_authorized={} physical={:?} interval_energy={:?}",
                q.time_bits,
                q.h_bits,
                q.lineage_id,
                p.previous_lineage_id,
                p.canonical.matrix.nnz,
                f.pivots,
                f.fill_insertions,
                f.policy.fill_slots,
                f.factor_capacity_bytes,
                f.rank,
                p.gauge,
                p.open_devices,
                p.checked_nodes,
                p.gauge_work,
                p.terminal_factor_work,
                p.factor_prepaid,
                p.solve_prepaid,
                q.physical_authorized,
                q.physical,
                e
            );
        }
        println!(
            "N6b1-scale comparison coordinates={} preflight={:?} comparison={:?} publication={:?} worst={:?} ledger_before_work={} ledger_after_work={} ledger_trial_work_delta={} peak_resident_bytes={} before_live_owners={} after_live_owners={} before_live_pins={} after_live_pins={}",
            r.common.checked_coordinates,
            r.common.preflight,
            r.common.comparison,
            r.common.publication,
            r.common.worst,
            before.work_spent,
            after.work_spent,
            after.work_spent - before.work_spent,
            after.peak_resident_bytes,
            before.live_owners,
            after.live_owners,
            before.live_pin_slots,
            after.live_pin_slots
        );
    }
    if !big {
        // Separately exercise genuine direct lower coarse with same actual predictor; no guess of target.
        let (coarse, cr) = job
            .accept_native_mna_driven_general_be_v1(
                permit.general_mut(),
                &shape,
                initial.values(),
                &program,
                &initial,
                target,
                lp,
                policy(),
                &NO,
            )
            .unwrap();
        check_values(
            &coarse,
            d.nodes,
            if rc { 4.5 } else { 5. },
            if rc { &[-4.5] } else { &[-8.5, 3.5] },
        );
        assert_eq!(coarse.descriptor().state.lineage_id, 5);
        assert_eq!(
            cr.terminal_factor.descriptor.source.nnz,
            r.proofs[0].unwrap().canonical.matrix.nnz
        );
    }
}
#[test]
fn rc_det_minus_one_exact_boundaries() {
    for (a, ok) in [
        (1., true),
        (0.25, false),
        (0.5, true),
        (0.5f64.next_down(), false),
    ] {
        run(true, 1, false, tol(a, a), ok);
    }
}
#[test]
fn rl_pulse_exact_three_lowers() {
    for (a, ok) in [(0.75, true), (0.25, false), (0.5, true)] {
        run(false, 1, false, tol(1., a), ok);
    }
    run(false, 1, true, tol(1., 0.75), true);
}
#[test]
#[ignore = "mandatory actual 100001 unknowns, initial and three real general lower solves"]
fn actual_general_adaptive_100001() {
    run(false, 49999, false, tol(1., 0.75), true);
}
#[inline(never)]
fn fail_deck(singular: bool) {
    let n = if singular { 2 } else { 1 };
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let mut d = Deck::new(n);
    d.add([10, 0, n, X, X], &[1.]);
    if singular {
        d.add([10, 1, n, X, X], &[1.]);
        d.add([3, 0, n, 1, n], &[2.]);
        d.add([3, 1, n, 0, n], &[1.]);
    }
    let a = j.import_u64(&d.tags, &NO).unwrap().0;
    let b = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(n, &a, &b, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j
        .import_f64(&[1., if singular { 2. } else { 0. }], &NO)
        .unwrap()
        .0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let lp = linear(n * n, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.general_mut(),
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
    let b = ctx.snapshot().unwrap();
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &pr,
            &i,
            2.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, Stage::Coarse);
    assert!(e.completed.common.preflight.is_some());
    assert_eq!(e.completed.common.steps, [None; 3]);
    assert_eq!(e.completed.proofs, [None; 3]);
    assert!(e.completed.common.comparison.is_none());
    let Cause::Lower { error } = e.cause else {
        panic!("expected actual lower")
    };
    let LowerCause::Diagnostic { cause, .. } = error.cause else {
        panic!("expected diagnostic")
    };
    if singular {
        let NativeMnaGeneralDiagnosticCauseV1::Factor(e) = cause else {
            panic!("expected actual singular factor")
        };
        assert!(matches!(
            e.cause,
            NativeCscLuCauseV1::Numeric {
                code: NativeCscLuFailureCodeV1::SingularZeroColumn,
                ..
            }
        ));
    } else {
        assert!(matches!(cause, NativeMnaGeneralDiagnosticCauseV1::Floating));
    }
    assert_eq!(i.descriptor(), old);
    same_live(b, ctx.snapshot().unwrap());
    // Adequate non-floating midpoint endpoint is a real retry with no old token replacement.
    let (v, r) = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &pr,
            &i,
            1.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap();
    assert!(matches!(v, Outcome::Accepted { .. }));
    assert_eq!(r.common.steps[0].unwrap().lineage_id, 2);
    assert!(r.proofs.iter().all(Option::is_some));
    drop(v);
    same_live(b, ctx.snapshot().unwrap());
}
#[test]
fn actual_floating_and_singular_diagnostic_prefix() {
    fail_deck(false);
    fail_deck(true);
}
#[test]
fn real_event_right_program_preflight_and_lower_refusals() {
    let d = Deck::rc();
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_u64(&d.tags, &NO).unwrap().0;
    let b = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(d.nodes, &a, &b, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[d.drive], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let tr = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vr = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &tr, &vr, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&d.guess, &NO).unwrap().0;
    let lp = linear(16, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.general_mut(),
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
            permit.general_mut(),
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
    assert_eq!(ev.as_slice(), d.guess);
    let old = ev.descriptor();
    assert_eq!(old.state.lineage_id, 2);
    let before = ctx.snapshot().unwrap();
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &left,
            &ev,
            2.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, Stage::Bind);
    assert!(matches!(e.cause, Cause::Bind { .. }));
    assert!(e.completed.common.preflight.is_none());
    assert_eq!(before.work_spent, ctx.snapshot().unwrap().work_spent);
    same_live(before, ctx.snapshot().unwrap());
    for (target, t, code) in [
        (
            2.,
            tol(-0., 1.),
            NativeMnaAdaptiveBeCodeV1::InvalidTolerance,
        ),
        (
            f64::NAN,
            tol(1., 1.),
            NativeMnaAdaptiveBeCodeV1::NonFiniteTarget,
        ),
        (
            0.,
            tol(1., 1.),
            NativeMnaAdaptiveBeCodeV1::NonIncreasingTarget,
        ),
    ] {
        let e = j
            .trial_native_mna_general_adaptive_be_v1(
                &mut permit,
                &s,
                &right,
                &ev,
                target,
                lp,
                policy(),
                t,
                &NO,
            )
            .unwrap_err();
        assert_eq!(e.stage, Stage::Preflight);
        assert!(matches!(e.cause,Cause::Input{code:c,..} if c==code));
        assert!(e.completed.common.grid.is_none());
        assert_eq!(e.completed.proofs, [None; 3]);
        same_live(before, ctx.snapshot().unwrap());
    }
    let mut bad = lp;
    bad.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &right,
            &ev,
            2.,
            bad,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, Stage::Coarse);
    assert!(matches!(
        e.cause,
        Cause::Lower {
            error: NativeMnaDrivenGeneralAcceptanceErrorV1 {
                cause: LowerCause::Policy {
                    error: NativeMnaGeneralPolicyErrorV1 {
                        code: NativeMnaGeneralPolicyCodeV1::TerminalMustCertified,
                        ..
                    },
                    ..
                },
                ..
            }
        }
    ));
    assert_eq!(e.completed.proofs, [None; 3]);
    same_live(before, ctx.snapshot().unwrap());
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &right,
            &ev,
            4.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, Stage::Coarse);
    assert!(matches!(
        e.cause,
        Cause::Lower {
            error: NativeMnaDrivenGeneralAcceptanceErrorV1 {
                cause: LowerCause::Lower(_),
                ..
            }
        }
    ));
    assert_eq!(e.completed.proofs, [None; 3]);
    same_live(before, ctx.snapshot().unwrap());
    let mut short = lp;
    short.correction.fill_slots = 9;
    let e = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &right,
            &ev,
            2.,
            short,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, Stage::Coarse);
    assert_eq!(e.completed.proofs, [None; 3]);
    let Cause::Lower { error } = e.cause else {
        panic!("actual lower")
    };
    let LowerCause::Direction { progress, .. } = error.cause else {
        panic!("actual correction failure")
    };
    assert!(matches!(
        progress.cause,
        NativeMnaGeneralDirectionCauseV1::Factor(_)
    ));
    same_live(before, ctx.snapshot().unwrap());
    let (q, r) = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &right,
            &ev,
            2.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap();
    proof(&r, 4, 10, 2, lp, 0);
    let Outcome::Accepted {
        midpoint,
        final_state,
    } = q
    else {
        panic!("expected real pair")
    };
    assert_eq!(r.common.steps[0].unwrap().lineage_id, 3);
    check_values(&midpoint, 3, 6., &[-6.]);
    check_values(&final_state, 3, 4., &[-4.]);
    assert_eq!(ev.descriptor(), old);
    drop((midpoint, final_state));
    same_live(before, ctx.snapshot().unwrap());
}
#[test]
fn actual_old_open_probe_non_wcdd_rc() {
    let d = Deck::rc();
    let l = limits(false);
    let (ctx, mut permit) =
        create_native_mna_driven_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j.import_u64(&d.tags, &NO).unwrap().0;
    let b = j.import_f64(&d.params, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(d.nodes, &a, &b, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[d.drive], &NO).unwrap().0;
    let ts = j.import_f64(&d.knots, &NO).unwrap().0;
    let v = j.import_f64(&d.table, &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&d.guess, &NO).unwrap().0;
    let gm = GmresPolicyV1 {
        restart: 4,
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let before = ctx.snapshot().unwrap();
    match j.accept_native_mna_driven_open_initial_v1(
        &mut permit,
        &s,
        &g,
        &pr,
        0.,
        gm,
        policy(),
        &NO,
    ) {
        Ok((state, receipt)) => {
            assert_eq!(state.as_slice(), d.guess);
            println!("genuine old open acceptance {receipt:?}");
            drop(state);
        }
        Err(e) => {
            println!("genuine old open refusal {e:?}");
            assert!(e.diagnostics.gauge.is_some());
            assert!(e.diagnostics.canonical.is_some());
            assert!(matches!(
                e.cause,
                NativeMnaDrivenOpenAcceptanceCauseV1::Diagnostic {
                    cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                    ..
                }
            ));
        }
    }
    same_live(before, ctx.snapshot().unwrap());
}
#[test]
fn actual_anchored_open_g0_at_coarse_and_fine() {
    let l = limits(false);
    let (ctx, mut permit) = create_native_mna_general_adaptive_be_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let a = j
        .import_u64(&[10, 0, 1, X, X, 0, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let b = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &a, &b, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[1., -0.], &NO).unwrap().0;
    let pr = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &v, &NO)
        .unwrap()
        .0;
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1, false);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(
            permit.general_mut(),
            &s,
            &g,
            &pr,
            0.,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let (out, r) = j
        .trial_native_mna_general_adaptive_be_v1(
            &mut permit,
            &s,
            &pr,
            &i,
            2.,
            lp,
            policy(),
            tol(1., 1.),
            &NO,
        )
        .unwrap();
    let Outcome::Accepted {
        midpoint,
        final_state,
    } = out
    else {
        panic!("actual grounded open pair")
    };
    assert_eq!(midpoint.as_slice(), [0.]);
    assert_eq!(final_state.as_slice(), [0.]);
    assert_eq!(r.common.checked_coordinates, 1);
    assert_eq!(r.common.worst.unwrap().difference_upper_bits, 0);
    for (k, p) in r.proofs.into_iter().enumerate() {
        let p = p.unwrap();
        assert_eq!(p.open_devices, u64::from(k != 1));
        assert_eq!(p.canonical.matrix.nnz, 1);
        assert_eq!(
            p.terminal_factor.rank,
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: 1 }
        );
        assert_eq!(p.factor_prepaid, 0);
        assert_eq!(p.solve_prepaid, 0);
    }
}
