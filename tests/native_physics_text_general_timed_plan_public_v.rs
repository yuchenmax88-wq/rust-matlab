//! Independent actual NVMNATEXT6 scoped general timed-plan service, no CLI assumptions.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Opt = NativePhysicsTextGeneralTimedPlanOptionsV1;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextGeneralTimedPlanCauseV1;
type Receipt = NativePhysicsTextGeneralTimedPlanReceiptV1;
type Error = NativePhysicsTextGeneralTimedPlanRunErrorV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-text-general-timed-plan-v/fixtures")
        .join(format!("{name}.txt"))
}
fn lp(cap: u64) -> NativeMnaGeneralLinearPolicyV1 {
    let correction = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::OrdinaryF64,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    NativeMnaGeneralLinearPolicyV1 {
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
fn opts(name: &str) -> Opt {
    Opt {
        file: NativePhysicsTextTimedPlanOptionsV1 {
            limits: ResourceLimitsV1 {
                resident_bytes: 768 << 20,
                work_credits: 1_000_000_000_000,
                payload_bytes: 256 << 20,
                disk_bytes: 0,
                workers: 1,
            },
            slots: LedgerSlotsV1 {
                jobs: 1,
                owners: 512,
                reservations: 512,
                pins: 512,
                metadata_bytes: 1_000_000,
            },
            input_bytes: std::fs::metadata(path(name)).unwrap().len(),
        },
        linear: lp(if name == "scale_100k" { 299998 } else { 4 }),
    }
}
fn run(
    name: &str,
    c: &mut dyn NativePhysicsTextGeneralTimedPlanConsumerV1,
) -> Result<Receipt, Error> {
    run_native_physics_text_general_timed_plan_v1(&path(name), opts(name), c, &NO)
}
fn proof(
    r: &NativeMnaDrivenGeneralAcceptanceReceiptV1,
    d: Desc,
    lp: NativeMnaGeneralLinearPolicyV1,
    nnz: u64,
    fill: u64,
    x: f64,
    correct: bool,
) {
    let a = &r.acceptance.acceptance;
    let e = a.nonlinear.final_eval_descriptor;
    let n = d.state.source.unknowns;
    assert_eq!(a.state, d.state);
    assert_eq!(r.acceptance.program, d.program);
    assert_eq!(r.linear, lp);
    assert_eq!(r.gauge.descriptor, e);
    assert_eq!(a.physical.descriptor, e);
    assert!(matches!(
        r.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    assert_eq!(e.numeric_nnz, nnz);
    assert_eq!(r.canonical.matrix.nnz, nnz);
    assert_eq!(r.canonical.matrix.shape, CscShapeV1 { rows: n, cols: n });
    assert_eq!(
        [r.canonical.matrix.ptr_owner, r.canonical.matrix.row_owner],
        e.numeric_coordinate_owner_ids
    );
    assert_eq!(r.canonical.matrix.value_owner, e.output_owner_ids[2]);
    let f = r.terminal_factor;
    assert_eq!(f.descriptor.source, r.canonical.matrix);
    assert_eq!(f.descriptor.policy, lp.terminal);
    assert_eq!(
        f.descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
    );
    assert_eq!(
        (f.descriptor.placements, f.descriptor.fill_insertions),
        (nnz + fill, fill)
    );
    assert_eq!(f.progress.pivots, n);
    assert_eq!(r.previous_lineage_id, d.state.predecessor_lineage_id);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(a.nonlinear.last_completed_projection, None);
    assert_eq!(a.nonlinear.last_completed_defect_refinement, None);
    assert_eq!(
        (
            a.nonlinear.work.normalization,
            a.nonlinear.work.normalized_csc
        ),
        (0, 0)
    );
    assert_eq!(
        a.nonlinear.work.solver,
        r.directions.factor_prepaid + r.directions.solve_prepaid
    );
    if correct {
        assert_eq!(
            a.disposition,
            NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
        );
        assert_eq!(a.nonlinear.counts.directions_completed, 1);
        let q = r.directions.last_completed.unwrap();
        assert_eq!(q.factor.descriptor.source, q.original_csc.matrix);
        assert_eq!(q.factor.descriptor.policy, lp.correction);
        assert_eq!(q.solve.factor, q.factor.descriptor);
        assert_eq!(q.solve.rhs_owner_id, q.negative_rhs.owner);
        assert_eq!(q.original_audit.checked_rows, n);
        assert_eq!(q.solve.progress.audited_rows, n);
        assert_ne!(
            q.original_csc.matrix.value_owner,
            r.canonical.matrix.value_owner
        );
        assert_ne!(q.solve.output_owner_id, d.state.x_owner_id);
    } else {
        assert_eq!(
            a.disposition,
            NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
        );
        assert!(r.directions.last_completed.is_none());
        assert_eq!(a.nonlinear.counts.directions_completed, 0);
    }
    let p = a.physical.physical;
    assert_eq!(
        (
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.capacitor_stored_j,
            p.inductor_stored_j
        ),
        (n as f64 * x * x, n as f64 * x * x, 0., 0.)
    );
    assert_eq!(p.power_balance_w, 0.);
    assert!(p.max_kcl_relative <= 64. * f64::EPSILON);
    match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
            assert_eq!(q.descriptor.row_len, 2 * n);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
            assert_eq!(q.initialized_values, 2 * n);
            assert!(
                !d.program
                    .drive_owner_ids
                    .contains(&q.descriptor.output_owner_id)
            );
            assert_ne!(q.descriptor.output_owner_id, d.state.x_owner_id);
        }
    }
}
struct Score {
    large: bool,
    steps: usize,
    confirm: bool,
    calls: u64,
    last: Option<Desc>,
}
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Score {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let n = if self.large { 100000 } else { 2 };
        let count = if self.large { 2 } else { 3 };
        let schedule = if self.large { 4 } else { 7 };
        let e = s.evidence();
        let l = s.linear_policy();
        assert_eq!(l, lp(if self.large { 299998 } else { 4 }));
        assert_eq!(e.structure.source.nodes, n);
        assert_eq!(e.structure.source.devices, 9 * (n / 2) - 1);
        assert_eq!(e.guess_count, n);
        assert_eq!(e.program_count, count);
        assert_eq!(e.initial_program_index, 0);
        assert_eq!(e.schedule.descriptor.schema_version, 2);
        assert_eq!(e.schedule.descriptor.count, schedule);
        assert_eq!(e.roster.descriptor.schedule, e.schedule.descriptor);
        assert_eq!(e.roster.descriptor.row_count, count - 1);
        assert_eq!(
            e.roster.scan.authorized,
            16 * u128::from(schedule) + 64 * u128::from(count - 1)
        );
        assert_eq!(e.initial_program, *s.program_bind_receipt(0).unwrap());
        for k in 0..count {
            let p = s.program_bind_receipt(k).unwrap();
            assert_eq!(p.descriptor.schema_version, 3);
            assert_eq!(p.descriptor.source_count, 2 * n);
            assert_eq!(p.descriptor.source, e.structure.source);
            assert_eq!(p.descriptor.knot_count, if k == 1 { 4 } else { 2 });
            for i in 0..k {
                assert_ne!(
                    p.descriptor.drive_owner_ids,
                    s.program_bind_receipt(i)
                        .unwrap()
                        .descriptor
                        .drive_owner_ids
                );
            }
        }
        assert!(s.program_bind_receipt(count).is_none());
        assert_eq!(
            e.rows_requested_bytes as u128,
            e.roster.descriptor.borrowed_row_bytes
        );
        let d = s.runner().current_descriptor();
        assert_eq!(d.state.x_owner_id, e.initial_guess_owner_id);
        assert_eq!(d.state.lineage_id, 1);
        assert_eq!(s.runner().active_program(), e.initial_program.descriptor);
        assert!(s.runner().older_descriptor().is_none());
        assert!(s.runner().current_as_slice().iter().all(|&v| v == 0.));
        for k in 1..=self.steps {
            self.step(s, k, n, l);
        }
        self.last = Some(s.runner().current_descriptor());
        if self.confirm {
            let before = s.job_snapshot().unwrap();
            for _ in 0..2 {
                let r = s.step().unwrap();
                assert!(r.selection.is_none());
                assert!(
                    matches!(r.outcome,Pull::Finished{last_step_index}if last_step_index==self.steps as u64)
                );
            }
            assert_eq!(before.work_spent, s.job_snapshot().unwrap().work_spent);
            assert!(s.terminal_confirmed());
        }
        Ok(())
    }
}
impl Score {
    #[inline(never)]
    fn step(
        &self,
        s: &mut Session<'_, '_, '_, '_, '_>,
        k: usize,
        n: u64,
        l: NativeMnaGeneralLinearPolicyV1,
    ) {
        let old = s.runner().current_descriptor();
        let older = s.runner().older_descriptor();
        let target = [0., 1., 1., 2., 2., 3., 4.][k];
        let tag = [0, 1, 3, 1, 3, 1, 2][k];
        let p = [0, 0, 1, 1, 2, 2, 2][k];
        let x = [0., 0., 0., 2., 3., 3., 3.][k];
        let program = s.program_bind_receipt(p).unwrap().descriptor;
        let r = s.step().unwrap();
        let now = s.runner().current_descriptor();
        assert_eq!(now.state.step_index, k as u64);
        assert_eq!(now.state.lineage_id, k as u64 + 1);
        assert_eq!(now.state.time_bits, f64::to_bits(target));
        assert_eq!(now.program, program);
        assert_eq!(s.runner().active_program(), program);
        assert_eq!(now.state.predecessor_lineage_id, Some(old.state.lineage_id));
        assert_eq!(s.runner().current_as_slice().len(), n as usize);
        assert!(s.runner().current_as_slice().iter().all(|&v| v == x));
        let nnz = 5 * (n / 2) - 1;
        let fill = n / 2 - 1;
        match r.outcome {
            Pull::Event {
                selection: q,
                acceptance: a,
                previous,
                retired,
            } => {
                let row = r.selection.unwrap();
                assert_eq!(
                    (
                        row.row_index,
                        row.schedule_ordinal,
                        row.right_program,
                        row.work.authorized
                    ),
                    (
                        if k == 2 { 0 } else { 1 },
                        k as u64,
                        program,
                        if k == 2 && !self.large { 128 } else { 64 }
                    )
                );
                assert_eq!(
                    (
                        q.ordinal,
                        q.method_tag,
                        q.target_time_bits,
                        q.work.authorized
                    ),
                    (k as u64, 3, target.to_bits(), 16)
                );
                assert_eq!(now.state.time_bits, old.state.time_bits);
                assert_eq!(now.state.h_bits, None);
                assert_eq!(a.previous_program, old.program);
                assert_eq!(previous.descriptor(), old);
                assert_eq!(
                    retired
                        .as_ref()
                        .map(NativeMnaDrivenRetiredStateV1::descriptor),
                    older
                );
                assert!(s.runner().older_descriptor().is_none());
                proof(&a.acceptance, now, l, nnz, fill, x, k == 4);
                assert_eq!(a.acceptance.gauge.open_devices, n);
                assert_eq!(
                    a.acceptance.acceptance.acceptance.physical.physical.energy,
                    None
                );
            }
            Pull::Advanced {
                selection: q,
                acceptance: a,
                retired,
            } => {
                assert!(r.selection.is_none());
                assert_eq!(
                    (
                        q.ordinal,
                        q.method_tag,
                        q.target_time_bits,
                        q.work.authorized
                    ),
                    (k as u64, tag, target.to_bits(), 16)
                );
                assert_eq!(now.state.h_bits, Some(1_f64.to_bits()));
                assert_eq!(s.runner().older_descriptor(), Some(old));
                assert_eq!(
                    retired
                        .as_ref()
                        .map(NativeMnaDrivenRetiredStateV1::descriptor),
                    older
                );
                assert_eq!(
                    a.older_lineage_id,
                    if tag == 2 {
                        older.map(|d| d.state.lineage_id)
                    } else {
                        None
                    }
                );
                proof(&a, now, l, nnz, fill, x, k == 3);
            }
            Pull::Finished { .. } => panic!("actual scheduled operation"),
        }
    }
}
fn score(large: bool, steps: usize, confirm: bool) -> Score {
    Score {
        large,
        steps,
        confirm,
        calls: 0,
        last: None,
    }
}
#[test]
fn actual_text6_general_two_event_and_partial_session() {
    for (steps, confirm) in [(0, false), (3, false), (6, false), (6, true)] {
        let mut s = score(false, steps, confirm);
        let r = run("coupled", &mut s).unwrap();
        assert_eq!(s.calls, 1);
        assert_eq!(r.summary.current, s.last.unwrap());
        assert_eq!(r.summary.last_step_index, steps as u64);
        assert_eq!(r.summary.exhausted, steps == 6);
        assert_eq!(r.summary.terminal_confirmed, confirm);
        assert_eq!(r.evidence.file_bytes, opts("coupled").file.input_bytes);
        let a = &r.initial.acceptance;
        let d = Desc {
            state: a.acceptance.acceptance.state,
            program: a.acceptance.program,
        };
        proof(a, d, lp(4), 4, 0, 0., false);
    }
}
#[test]
#[ignore = "actual 100k Text6 connected nonsymmetric roster and numerical correction"]
fn actual_100k_text6_connected_general() {
    let mut s = score(true, 3, true);
    let r = run("scale_100k", &mut s).unwrap();
    assert!(r.summary.exhausted && r.summary.terminal_confirmed);
    assert_eq!(r.summary.last_step_index, 3);
    assert_eq!(r.evidence.structure.source.nodes, 100000);
    assert_eq!(r.evidence.file_bytes, opts("scale_100k").file.input_bytes);
}
#[derive(Default)]
struct Never(u64);
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Never {
    fn consume(&mut self, _: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.0 += 1;
        panic!("invalid ingress reached actual callback")
    }
}
impl NativePhysicsTextTimedPlanConsumerV1 for Never {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.0 += 1;
        panic!("Text4 must reject Text6")
    }
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Never {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextOpenTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.0 += 1;
        panic!("Text5 must reject Text6")
    }
}
#[test]
fn actual_marker_eof_units_and_lower_policy_failures_no_callback() {
    for (name, stage) in [
        ("marker4", Stage::Header),
        ("marker5", Stage::Header),
        ("extra_eof", Stage::End),
        ("missing_end", Stage::End),
        ("wrong_unit", Stage::Parameters),
        ("negative_drive", Stage::ProgramBind),
        ("wrong_row", Stage::RosterBind),
    ] {
        let mut c = Never::default();
        let e = run(name, &mut c).unwrap_err();
        assert_eq!(e.stage, stage, "{name}: {e:?}");
        assert_eq!(c.0, 0);
        assert!(e.initial.is_none() && e.summary.is_none());
        if stage == Stage::Header {
            assert!(matches!(
                e.cause,
                Cause::Ingress {
                    cause: NativePhysicsCauseV1::TextSyntax { offset: 0 }
                }
            ));
        }
        if name == "negative_drive" {
            assert!(
                matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Drive{error}}if matches!(error.cause,NativeMnaDriveCauseV1::Input{code:NativeMnaDriveCodeV1::NegativeConductance,..}))
            );
        }
        if name == "wrong_row" {
            assert!(
                matches!(e.cause,Cause::RosterBind{error}if matches!(error.cause,NativeMnaDrivenTimedEventRosterCauseV1::Input{code:NativeMnaDrivenTimedEventRosterCodeV1::MisalignedRow}))
            );
        }
    }
    let mut c = Never::default();
    let base = opts("coupled").file;
    let e = run_native_physics_text_timed_plan_v1(&path("coupled"), base, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Header);
    let e = run_native_physics_text_open_timed_plan_v1(&path("coupled"), base, &mut c, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Header);
    assert_eq!(c.0, 0);
    let mut o = opts("coupled");
    o.file.input_bytes -= 1;
    let e = run_native_physics_text_general_timed_plan_v1(&path("coupled"), o, &mut c, &NO)
        .unwrap_err();
    assert!(matches!(
        e.cause,
        Cause::Ingress {
            cause: NativePhysicsCauseV1::InputLimit { .. }
        }
    ));
    let mut o = opts("coupled");
    o.linear.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
    let e = run_native_physics_text_general_timed_plan_v1(&path("coupled"), o, &mut c, &NO)
        .unwrap_err();
    assert_eq!(e.stage, Stage::Start);
    assert!(e.evidence.is_some());
    assert!(e.initial.is_none() && e.summary.is_none());
    assert!(
        matches!(e.cause,Cause::Start{error:NativeMnaDrivenGeneralTimedEventRosterErrorV1::Timed{selection:None,error:NativeMnaDrivenGeneralTimedEventErrorV1::Initial{error,..}}}if matches!(error.cause,NativeMnaDrivenGeneralAcceptanceCauseV1::Policy{error,..}if error.code==NativeMnaGeneralPolicyCodeV1::TerminalMustCertified&&error.work.authorized==128))
    );
    let mut o = opts("fill4");
    o.linear = lp(9);
    let e =
        run_native_physics_text_general_timed_plan_v1(&path("fill4"), o, &mut c, &NO).unwrap_err();
    assert_eq!(e.stage, Stage::Start);
    assert!(
        matches!(e.cause,Cause::Start{error:NativeMnaDrivenGeneralTimedEventRosterErrorV1::Timed{error:NativeMnaDrivenGeneralTimedEventErrorV1::Initial{error,..},..}}if matches!(error.cause,NativeMnaDrivenGeneralAcceptanceCauseV1::Diagnostic{cause:NativeMnaGeneralDiagnosticCauseV1::Factor(f),..}if matches!(f.cause,NativeCscLuCauseV1::Input{code:NativeCscLuFailureCodeV1::FillLimit,need:Some(10),cap:Some(9),..})))
    );
    assert_eq!(c.0, 0);
}
#[derive(Default)]
struct Legacy(u64);
impl NativePhysicsTextOpenTimedPlanConsumerV1 for Legacy {
    fn consume(
        &mut self,
        s: &mut NativePhysicsTextOpenTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.0 += 1;
        assert!(matches!(
            s.step().unwrap().outcome,
            NativeMnaDrivenOpenTimedEventPullV1::Advanced { .. }
        ));
        let old = s.runner().current_descriptor();
        let e = s.step().unwrap_err();
        assert!(
            matches!(e,NativeMnaDrivenOpenTimedEventRosterErrorV1::Timed{selection:Some(q),error:NativeMnaDrivenOpenTimedEventErrorV1::Event{error,..}}if q.schedule_ordinal==2&&matches!(error.cause,NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic{cause:NativeMnaOpenDiagnosticCauseV1::Unproven,..}))
        );
        assert_eq!(s.runner().current_descriptor(), old);
        assert_eq!(s.runner().current_as_slice(), [0., 0.]);
        Ok(())
    }
}
#[test]
fn actual_same_bytes_text5_legacy_rank_refuses_while_text6_accepts() {
    let mut c = Legacy::default();
    let e = run_native_physics_text_open_timed_plan_v1(
        &path("marker5"),
        opts("marker5").file,
        &mut c,
        &NO,
    )
    .unwrap_err();
    assert_eq!(c.0, 1);
    assert_eq!(e.stage, Stage::Consumer);
    assert_eq!(e.summary.unwrap().last_step_index, 1);
    let mut s = score(false, 3, false);
    let r = run("coupled", &mut s).unwrap();
    assert_eq!(r.summary.last_step_index, 3);
    assert!(!r.summary.terminal_confirmed);
}
