//! Independently preregistered real Text6/schema8 host observation verification.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{path::PathBuf, sync::atomic::AtomicBool};
static NO: AtomicBool = AtomicBool::new(false);
type Opt = NativePhysicsTextGeneralTimedPlanObservationOptionsV1;
type Sel = NativePhysicsObservationSelectionV2;
type RE = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type TE = NativeMnaDrivenGeneralTimedEventErrorV1;
type EC = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
type AC = NativeMnaDrivenGeneralAcceptanceCauseV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type GC = NativeMnaGeneralDiagnosticCauseV1;
type LC = NativeCscLuCauseV1;
type LF = NativeCscLuFailureCodeV1;
type FC = NativePhysicsTextGeneralTimedPlanCauseV1;
fn path(new: bool, name: &str) -> PathBuf {
    let sub = if new {
        "validation/native-text-general-timed-plan-observation-v/fixtures"
    } else {
        "validation/native-text-general-timed-plan-v/fixtures"
    };
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(sub)
        .join(format!("{name}.txt"))
}
fn options(deck: &std::path::Path, c: u64, t: u64, selection: Sel) -> Opt {
    let correction = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::OrdinaryF64,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: c,
    };
    Opt {
        observation: NativePhysicsTextTimedPlanObservationOptionsV1 {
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
                metadata_bytes: 8_000_000,
            },
            input_bytes: std::fs::metadata(deck).unwrap().len(),
            response_bytes: 128 << 20,
            selection,
        },
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
            terminal: NativeCscLuPolicyV1 {
                profile: NativeCscLuProfileV1::CertifiedPivots,
                fill_slots: t,
                ..correction
            },
        },
    }
}
fn frames(raw: &[u8]) -> Vec<&str> {
    let s = std::str::from_utf8(raw).unwrap();
    assert!(s.ends_with('\n') && s.is_ascii());
    s.lines()
        .inspect(|l| {
            assert!(l.len() < 4096 && l.starts_with("{\"schema\":8,\"kind\":"));
        })
        .collect()
}
fn kind(s: &str, k: &str) {
    assert!(
        s.starts_with(&format!("{{\"schema\":8,\"kind\":\"{k}\"")),
        "{s}"
    );
}
fn owner(id: ResourceOwnerIdV1) -> String {
    format!("[{},{}]", id.slot, id.generation)
}
fn value(s: &str, i: u64, x: f64) {
    assert!(
        s.contains(&format!(
            "{{\"index\":{i},\"unit\":\"V\",\"bits\":\"{:016x}\"",
            x.to_bits()
        )) || (x == 0.
            && s.contains(&format!(
                "{{\"index\":{i},\"unit\":\"V\",\"bits\":\"8000000000000000\""
            ))),
        "{s}"
    );
}
#[inline(never)]
fn actual_coupled(
    profile: NativeCscLuProfileV1,
    scaling: NativeCscLuScalingV1,
    audit: NativeCscLuAuditV1,
    range: bool,
) {
    let p = path(false, "coupled");
    let mut o = options(
        &p,
        4,
        4,
        if range {
            Sel::Range { start: 1, count: 1 }
        } else {
            Sel::All
        },
    );
    o.linear.correction.profile = profile;
    o.linear.correction.scaling = scaling;
    o.linear.terminal.scaling = scaling;
    o.linear.solve.audit = audit;
    let mut raw = Vec::new();
    let r =
        run_native_physics_text_general_timed_plan_observation_v1(&p, o, &mut raw, &NO).unwrap();
    let q = r.progress.common;
    assert_eq!(
        (
            q.accepted_prefix,
            q.emitted_prefix,
            q.committed_event_prefix,
            q.emitted_event_prefix
        ),
        (7, 7, 2, 2)
    );
    assert!(q.terminal_confirmed && q.exhausted && q.footer_emitted && !q.failure_emitted);
    assert_eq!(r.progress.linear_proofs_flushed, 7);
    assert!(!r.progress.failure_prefix_flushed && !r.progress.failure_active_flushed);
    assert_eq!(q.response_bytes, raw.len() as u64);
    assert_eq!(q.flushed_bytes, q.response_bytes);
    assert_eq!(r.file.summary.last_step_index, 6);
    let a = &r.file.initial.acceptance;
    assert_eq!(a.terminal_factor.descriptor.source, a.canonical.matrix);
    assert_eq!(
        a.terminal_factor.descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: 2 }
    );
    assert_eq!(a.linear, o.linear);
    let z = frames(&raw);
    assert_eq!(z.len(), 30);
    kind(z[0], "header");
    kind(z[29], "end");
    let x = [0., 0., 0., 2., 3., 3., 3.];
    let tags = ["initial", "be", "event", "be", "event", "be", "bdf2"];
    for (k, v) in x.into_iter().enumerate() {
        let b = z[1 + 4 * k];
        let p = z[2 + 4 * k];
        let w = z[3 + 4 * k];
        let e = z[4 + 4 * k];
        kind(b, "state_begin");
        kind(p, "linear_proof");
        kind(w, "observations");
        kind(e, "state_end");
        assert!(b.contains(&format!("\"ordinal\":{k},\"role\":\"{}\"", tags[k])));
        assert!(b.contains(&format!("\"lineage\":{}", k + 1)));
        assert!(p.contains("\"rank\":\"proven_non_singular\",\"rank_pivots\":2"));
        assert!(p.contains("\"nnz\":4,\"prepaid\":24"));
        if k == 3 || k == 4 {
            assert!(p.contains("\"last_completed\":{\"input_x_owner\""));
        } else {
            assert!(p.contains("\"last_completed\":null"));
        }
        if !range {
            value(w, 0, v);
        }
        value(w, 1, v);
    }
    let c = a.canonical.matrix;
    let f = a.terminal_factor.descriptor;
    for id in [
        c.ptr_owner,
        c.row_owner,
        c.value_owner,
        f.factor_owner_ids[0],
        f.factor_owner_ids[1],
    ] {
        assert!(z[2].contains(&owner(id)));
    }
    assert!(z[26].contains("\"last_completed\":null"));
}
#[test]
fn schema8_actual_coupled_wire_and_policy() {
    for profile in [
        NativeCscLuProfileV1::OrdinaryF64,
        NativeCscLuProfileV1::CertifiedPivots,
    ] {
        for scaling in [
            NativeCscLuScalingV1::None,
            NativeCscLuScalingV1::ExactPowerOfTwoRows,
        ] {
            for audit in [
                NativeCscLuAuditV1::ExactComponentwise,
                NativeCscLuAuditV1::RoundedComponentwise,
            ] {
                actual_coupled(profile, scaling, audit, false);
            }
        }
    }
    actual_coupled(
        NativeCscLuProfileV1::OrdinaryF64,
        NativeCscLuScalingV1::None,
        NativeCscLuAuditV1::ExactComponentwise,
        true,
    );
}
#[inline(never)]
fn failure_event(name: &str, cap: u64, term: u64) {
    let p = path(true, name);
    let o = options(&p, cap, term, Sel::All);
    let mut raw = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(&p, o, &mut raw, &NO)
        .unwrap_err();
    assert!(e.output.is_none());
    let q = e.progress.common;
    assert_eq!(
        (
            q.accepted_prefix,
            q.emitted_prefix,
            q.committed_event_prefix,
            q.emitted_event_prefix
        ),
        (2, 2, 0, 0)
    );
    assert!(q.failure_emitted && q.footer_emitted && !q.terminal_confirmed);
    assert_eq!(e.progress.linear_proofs_flushed, 2);
    assert!(e.progress.failure_prefix_flushed && e.progress.failure_active_flushed);
    let f = e.file.unwrap();
    let FC::Consumer {
        last_step_error:
            Some(RE::Timed {
                selection: Some(row),
                error: TE::Event { selection, error },
            }),
        ..
    } = f.cause
    else {
        panic!("actual same-time Event refusal")
    };
    assert_eq!(row.schedule_ordinal, 2);
    assert_eq!(selection.ordinal, 2);
    assert!(error.terminal_factor.is_none());
    let s = f.summary.unwrap();
    assert_eq!(s.last_step_index, 1);
    assert_eq!(s.current.state.lineage_id, 2);
    assert_ne!(s.active_program, row.right_program);
    let z = frames(&raw);
    assert_eq!(z.len(), 13);
    kind(z[9], "linear_failure_prefix");
    kind(z[10], "linear_failure_active");
    kind(z[11], "failure");
    kind(z[12], "end");
    for v in &z[9..12] {
        assert!(v.contains("\"attempted_ordinal\":2"));
    }
    match name {
        "floating" => {
            assert!(matches!(
                error.cause,
                EC::Diagnostic {
                    cause: GC::Floating,
                    ..
                }
            ));
            assert!(error.canonical.is_none());
            assert!(matches!(
                error.gauge.unwrap().outcome,
                NativeMnaVoltageGaugeOutcomeV1::Floating { .. }
            ));
            assert!(z[10].contains("\"lane\":\"diagnostic\""));
        }
        "singular" | "uncertified" => {
            let EC::Diagnostic {
                cause: GC::Factor(lu),
                ..
            } = error.cause
            else {
                panic!("genuine terminal failure")
            };
            let want = if name == "singular" {
                LF::SingularZeroColumn
            } else {
                LF::UnprovenPivot
            };
            assert!(matches!(lu.cause,LC::Numeric{code,..}if code==want));
            assert_eq!(
                error.canonical.unwrap().matrix.nnz,
                if name == "singular" { 0 } else { 4 }
            );
            assert_eq!(lu.site.column, Some(if name == "singular" { 0 } else { 1 }));
            assert!(z[10].contains(&format!("\"code\":\"{want:?}\"")));
        }
        "event_fill" => {
            let EC::Direction { progress, .. } = error.cause else {
                panic!("genuine active direction")
            };
            let DC::Factor(lu) = progress.cause else {
                panic!("genuine factor refusal")
            };
            assert!(matches!(
                lu.cause,
                LC::Input {
                    code: LF::FillLimit,
                    need: Some(10),
                    cap: Some(9),
                    ..
                }
            ));
            assert!(
                progress.original_csc.is_some()
                    && progress.negative_rhs.is_some()
                    && progress.factor.is_none()
                    && progress.solve.is_none()
                    && progress.original_audit.is_none()
            );
            assert!(
                z[10].contains("\"lane\":\"direction\"") && z[10].contains("\"need\":10,\"cap\":9")
            );
        }
        _ => panic!("unknown fixture"),
    }
}
#[test]
fn schema8_actual_event_diagnostic_and_active_prefix() {
    for (n, c, t) in [
        ("floating", 1, 1),
        ("singular", 1, 1),
        ("uncertified", 4, 4),
        ("event_fill", 9, 10),
    ] {
        failure_event(n, c, t);
    }
}
fn cmp_exact(r: NativeCscLuRatioV1) -> std::cmp::Ordering {
    assert_ne!(r.denominator_mantissa, 0);
    let e = r.numerator_exponent - r.denominator_exponent;
    let a = u128::from(r.numerator_mantissa) * ((1_u128 << 55) - 1);
    let b = u128::from(r.denominator_mantissa);
    if e >= 0 {
        a.checked_shl(e as u32).unwrap().cmp(&b)
    } else {
        a.cmp(&b.checked_shl((-e) as u32).unwrap())
    }
}
#[test]
fn schema8_actual_exact_solve_residue() {
    let p = path(true, "exact_solve_refusal");
    let o = options(&p, 1, 1, Sel::All);
    let mut raw = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(&p, o, &mut raw, &NO)
        .unwrap_err();
    assert!(e.output.is_none());
    assert_eq!(e.progress.common.accepted_prefix, 1);
    assert_eq!(e.progress.common.emitted_prefix, 1);
    assert_eq!(e.progress.linear_proofs_flushed, 1);
    assert!(e.progress.failure_prefix_flushed && e.progress.failure_active_flushed);
    let FC::Consumer {
        last_step_error:
            Some(RE::Timed {
                selection: None,
                error: TE::Advance { selection, error },
            }),
        ..
    } = e.file.unwrap().cause
    else {
        panic!("genuine BE refusal")
    };
    assert_eq!(selection.ordinal, 1);
    let AC::Direction { progress, .. } = error.cause else {
        panic!("genuine correction direction")
    };
    assert!(
        progress.original_csc.is_some()
            && progress.negative_rhs.is_some()
            && progress.factor.is_some()
            && progress.solve.is_none()
            && progress.original_audit.is_none()
    );
    let DC::Solve(lu) = progress.cause else {
        panic!("actual solve refusal")
    };
    assert_eq!(lu.stage, NativeCscLuStageV1::AuditRows);
    let LC::Residual {
        evidence: NativeCscLuAuditEvidenceV1::Exact { lower, upper },
        tolerance_bits: 0,
    } = lu.cause
    else {
        panic!("exact componentwise residue")
    };
    // RN(1/3)*3 = 1 - 2^-54, exact residual/denominator=1/(2^55-1).
    assert_ne!(lower.numerator_mantissa, 0);
    assert_ne!(cmp_exact(lower), std::cmp::Ordering::Greater);
    assert_ne!(cmp_exact(upper), std::cmp::Ordering::Less);
    let z = frames(&raw);
    assert_eq!(z.len(), 9);
    kind(z[5], "linear_failure_prefix");
    kind(z[6], "linear_failure_active");
    assert!(z[6].contains("\"kind\":\"solve\"") && z[6].contains("\"kind\":\"residual\""));
}
#[test]
fn schema8_actual_preconsumer_and_range_refusal() {
    for (name, c, t) in [("marker5", 4, 4), ("missing_end", 4, 4), ("fill4", 10, 9)] {
        let p = path(false, name);
        let mut raw = Vec::new();
        let e = run_native_physics_text_general_timed_plan_observation_v1(
            &p,
            options(&p, c, t, Sel::All),
            &mut raw,
            &NO,
        )
        .unwrap_err();
        assert!(raw.is_empty());
        assert_eq!(e.progress.common.accepted_prefix, 0);
        assert_eq!(e.progress.linear_proofs_flushed, 0);
        assert!(e.file.is_some());
    }
    let p = path(false, "coupled");
    let mut raw = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(
        &p,
        options(&p, 4, 4, Sel::Range { start: 2, count: 1 }),
        &mut raw,
        &NO,
    )
    .unwrap_err();
    assert!(raw.is_empty());
    assert_eq!(e.progress.common.accepted_prefix, 1);
    assert_eq!(e.progress.common.emitted_prefix, 0);
    assert!(e.output.is_some());
    assert_eq!(e.progress.linear_proofs_flushed, 0);
}
#[test]
#[ignore = "Actual generated 20,573,709B connected 100k general timed input; run separately after generator SHA verification"]
fn schema8_actual_100k_range() {
    let p = path(false, "scale_100k");
    let mut raw = Vec::new();
    let r = run_native_physics_text_general_timed_plan_observation_v1(
        &p,
        options(
            &p,
            299998,
            299998,
            Sel::Range {
                start: 99999,
                count: 1,
            },
        ),
        &mut raw,
        &NO,
    )
    .unwrap();
    assert_eq!(r.file.evidence.structure.source.nodes, 100000);
    assert_eq!(r.file.evidence.structure.source.devices, 449999);
    assert_eq!(r.file.evidence.file_bytes, 20573709);
    assert_eq!(r.progress.common.accepted_prefix, 4);
    assert_eq!(r.progress.linear_proofs_flushed, 4);
    assert!(r.progress.common.footer_emitted);
    let z = frames(&raw);
    assert_eq!(z.len(), 18);
    for (k, v) in [0., 0., 0., 2.].into_iter().enumerate() {
        let p = z[2 + 4 * k];
        kind(p, "linear_proof");
        assert!(p.contains("\"source_nnz\":249999"));
        assert!(p.contains("\"placements\":299998,\"fill_insertions\":49999,\"pivots\":100000"));
        value(z[3 + 4 * k], 99999, v);
    }
}
