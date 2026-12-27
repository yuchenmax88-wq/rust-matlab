#![cfg(feature = "runtime-mixed-host-experimental")]
use ruat::runtime_experimental::host::mixed_v1::*;
use ruat::runtime_experimental::host::{Handle, InputSpec, Named};
use std::sync::atomic::{AtomicBool, Ordering};
fn seq(p: impl IntoIterator<Item = MixedPieceV1>) -> MixedSequenceV1 {
    let mut s = MixedSequenceV1::new();
    for p in p {
        s.push(p).unwrap();
    }
    s
}
fn specs(m: u64) -> Vec<InputSpec> {
    vec![
        InputSpec::dense("H", [1, m], 8 * m, false),
        InputSpec::dense("X", [m, 1], 16 * m, true),
        InputSpec::dense("K", [1, 1], 8, false),
        InputSpec::dense("Z", [1, 1], 8, false),
        InputSpec::dense("N", [1, 1], 8, false),
    ]
}
fn draft<'a>() -> (MixedBuilderV1<'a>, MixedSequenceV1, MixedDefinitionV1) {
    let mut t = MixedBuilderV1::new();
    let a = t.numeric("Saved=X; P=Z;").unwrap();
    let b = t.numeric("P=gemm_f64(H,X);").unwrap();
    let c = t.numeric("Y=X;").unwrap();
    let d = t.numeric("R=gemm_f64(V,U);").unwrap();
    let branch = MixedPieceV1::if_else(
        "P",
        "Z",
        seq([MixedPieceV1::call("step", &["K", "X"], "X").unwrap()]),
        seq([MixedPieceV1::identity()]),
    )
    .unwrap();
    let root = seq([
        a,
        MixedPieceV1::repeat("N", 2, seq([b, branch])).unwrap(),
        c,
    ]);
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([d])).unwrap();
    (t, root, child)
}
fn make(m: u64) -> VerifiedMixedPlanV1 {
    let (t, root, child) = draft();
    assert_eq!(
        t.compile_quote().unwrap(),
        MixedCompileQuoteV1 {
            source_bytes: 53,
            work: 48080256,
            payload_bytes: 1034880
        }
    );
    t.compile(root, child, &specs(m), &AtomicBool::new(false))
        .unwrap()
}
fn hx(id: [u8; 32]) -> String {
    id.iter().map(|v| format!("{v:02x}")).collect()
}
fn h(shape: [u64; 2], v: Vec<f64>) -> Handle {
    Handle::dense(shape, v).unwrap()
}
fn named(m: u64, x: Handle, k: f64, z: f64, n: f64, shared: bool) -> Named {
    let mut sense = vec![0.; m as usize];
    sense[0] = 1.;
    let z = h([1, 1], vec![z]);
    let n = if shared {
        z.clone()
    } else {
        h([1, 1], vec![n])
    };
    vec![
        ("H".into(), h([1, m], sense)),
        ("X".into(), x),
        ("K".into(), h([1, 1], vec![k])),
        ("Z".into(), z),
        ("N".into(), n),
    ]
}
fn words(h: &Handle) -> Vec<u64> {
    h.as_f64().unwrap().iter().map(|v| v.to_bits()).collect()
}
struct NumericCase {
    m: u64,
    name: &'static str,
    shared: bool,
    external: bool,
    expect: [u64; 17],
}
fn numeric_case(p: &VerifiedMixedPlanV1, c: &NumericCase) {
    let m = c.m;
    let mut raw = if m == 3 {
        vec![-4., 8., -0.]
    } else {
        (0..128)
            .map(|i| match i {
                0 => -8.,
                1 => -0.,
                _ => f64::from(i % 17 - 8),
            })
            .collect()
    };
    if c.name == "equal" {
        raw[0] = -0.;
    }
    let (k, z, n) = match c.name {
        "one_call" => (-0.5, 0., 2.),
        "equal" => (0.5, 0., 2.),
        "zero" => (0.5, 0., 0.),
        _ => (0.5, 2., 2.),
    };
    let parent = c.external.then(|| {
        let mut v = vec![111.; m as usize];
        v.extend_from_slice(&raw);
        h([m, 2], v)
    });
    let x = if let Some(parent) = &parent {
        parent.column(2).unwrap()
    } else {
        h([m, 1], raw.clone())
    };
    let input = named(m, x.clone(), k, z, n, c.shared);
    let cancel = AtomicBool::new(false);
    let exact = p.quote(c.expect[0]).unwrap();
    let limits = MixedJobLimitsV1 {
        resident_bytes: exact.backing_bytes,
        work: exact.total_work,
        payload_bytes: exact.payload_bytes,
        response_bytes: exact.response_bytes,
    };
    let r = p.execute(&input, limits, &cancel).unwrap();
    let s = r.receipt;
    assert_eq!(s.quote, exact);
    assert_eq!(
        [
            s.quote.ingress_bytes,
            s.ingress_unique_roots,
            s.progress.kernels,
            s.progress.regions,
            s.progress.started,
            s.progress.returned,
            s.progress.latches,
            s.progress.predicates,
            s.progress.peak,
            s.progress.final_live,
            s.census_cuts,
            s.census_candidates,
            s.census_references,
            s.storage.created_dense_capacity,
            s.storage.gemm_borrowed_bytes,
            s.storage.gemm_output_bytes,
            s.storage.gemm_work
        ],
        c.expect,
        "{} {}",
        m,
        c.name
    );
    assert_eq!(
        (
            s.progress.frame_copy_bytes,
            s.progress.return_copy_bytes,
            s.storage.gemm_input_copy_bytes,
            s.storage.view_numeric_bytes_copied
        ),
        (0, 0, 0, 0)
    );
    let gain = match c.name {
        "one_call" => Some(-0.5),
        "equal" | "zero" => None,
        _ => Some(0.25),
    };
    let want = raw
        .iter()
        .map(|a| match gain {
            Some(g) => {
                let v = a * g;
                if v == 0. { 0 } else { v.to_bits() }
            }
            None => a.to_bits(),
        })
        .collect::<Vec<_>>();
    let pred = match c.name {
        "zero" => z,
        "equal" => 0.,
        "one_call" => raw[0] * (-0.5),
        _ => raw[0] * 0.5,
    };
    assert_eq!(r.bindings().count(), 8);
    for (name, input_h) in &input {
        if name != "X" {
            assert_eq!(words(r.get(name).unwrap()), words(input_h));
            assert!(r.get(name).unwrap().same_handle(input_h));
        }
    }
    assert_eq!(words(r.get("P").unwrap()), vec![pred.to_bits()]);
    assert_eq!(
        words(r.get("Saved").unwrap()),
        raw.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
    assert!(r.get("Saved").unwrap().same_handle(&x));
    assert_eq!(words(r.get("X").unwrap()), want);
    assert_eq!(words(r.get("Y").unwrap()), want);
    assert!(r.get("Y").unwrap().same_handle(r.get("X").unwrap()));
    assert_eq!(r.get("Y").unwrap().same_handle(&x), gain.is_none());
    assert_eq!(
        words(&x),
        raw.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
    if let Some(parent) = parent {
        assert!(x.shares_backing(&parent));
        assert_eq!(x.offset_bytes().unwrap(), 8 * m);
    }
}
#[test]
fn public_mixed_v1_all_frozen_price_fields_and_independent_numeric_jobs() {
    for m in [3, 128] {
        let p = make(m);
        let (request, identity, price) = expected_price(m, p.price());
        assert_eq!(hx(p.request_id()), request);
        assert_eq!(hx(p.identity()), identity);
        assert_eq!(hx(p.price_id()), price);
        assert_eq!(
            hx(p.source_sha256()),
            "c57f967ca1e44b3ecd06f1ab69c2b2a559f159ed785a0dc5b1db7a28a9a05893"
        );
        for c in NUM_CASES.iter().filter(|c| c.m == m) {
            numeric_case(&p, c);
        }
        let clone = p.clone();
        assert_eq!(clone.price_id(), p.price_id());
    }
}
fn refusal(
    p: &VerifiedMixedPlanV1,
    v: &Named,
    l: MixedJobLimitsV1,
    code: &str,
    phase: MixedPhaseV1,
) {
    let e = p.execute(v, l, &AtomicBool::new(false)).unwrap_err();
    assert_eq!(
        (e.code, e.stage, e.phase, e.kernels_started),
        (code, MixedStageV1::Run, Some(phase), 0)
    );
}
#[test]
fn public_mixed_v1_resource_priority_atomic_and_recovery() {
    let p = make(3);
    let x = h([3, 1], vec![-4., 8., -0.]);
    let v = named(3, x.clone(), 0.5, 2., 2., false);
    let q = p.quote(72).unwrap();
    let exact = MixedJobLimitsV1 {
        resident_bytes: q.backing_bytes,
        work: q.total_work,
        payload_bytes: q.payload_bytes,
        response_bytes: 0,
    };
    assert!(p.execute(&v, exact, &AtomicBool::new(false)).is_ok());
    refusal(
        &p,
        &v,
        MixedJobLimitsV1 {
            resident_bytes: exact.resident_bytes - 1,
            ..exact
        },
        "C7_BACKING_LIMIT",
        MixedPhaseV1::AfterCount,
    );
    refusal(
        &p,
        &v,
        MixedJobLimitsV1 {
            work: exact.work - 1,
            ..exact
        },
        "C7_WORK_LIMIT",
        MixedPhaseV1::AfterCount,
    );
    refusal(
        &p,
        &v,
        MixedJobLimitsV1 {
            work: q.admission_work,
            ..exact
        },
        "C7_WORK_LIMIT",
        MixedPhaseV1::AfterCount,
    );
    refusal(
        &p,
        &v,
        MixedJobLimitsV1 {
            payload_bytes: exact.payload_bytes - 1,
            ..exact
        },
        "C7_PAYLOAD_LIMIT",
        MixedPhaseV1::AfterCount,
    );
    let mut bad = v.clone();
    bad[1].1 = h([1, 3], vec![-4., 8., -0.]);
    refusal(
        &p,
        &bad,
        MixedJobLimitsV1 {
            work: q.admission_work - 1,
            ..exact
        },
        "C7_ADMISSION_WORK_LIMIT",
        MixedPhaseV1::Entry,
    );
    refusal(&p, &bad, exact, "R_A03B_SHAPE", MixedPhaseV1::Entry);
    bad[1].1 = h([3, 3], vec![0.; 9]).column(1).unwrap();
    refusal(&p, &bad, exact, "R_A03B_LAYOUT", MixedPhaseV1::Entry);
    for n in [-1., 0.5, 3.] {
        let bad = named(3, x.clone(), 0.5, 0., n, false);
        refusal(&p, &bad, exact, "C6_COUNT", MixedPhaseV1::BeforeCount);
    }
    let invalid = MixedJobLimitsV1 {
        response_bytes: 2 * 1024 * 1024 + 1,
        ..exact
    };
    refusal(&p, &v, invalid, "R_A03B_CAPABILITY", MixedPhaseV1::Entry);
    let cancel = AtomicBool::new(true);
    let e = p.execute(&v, invalid, &cancel).unwrap_err();
    assert_eq!(
        (e.code, e.phase, e.kernels_started),
        ("R_CANCELLED", Some(MixedPhaseV1::Entry), 0)
    );
    cancel.store(false, Ordering::Release);
    assert!(p.execute(&v, exact, &cancel).is_ok());
    assert_eq!(
        words(&x),
        vec![(-4f64).to_bits(), 8f64.to_bits(), (-0f64).to_bits()]
    );
}
#[test]
fn public_mixed_v1_compile_cancellation_foreign_and_limits() {
    let (t, root, child) = draft();
    let e = t
        .compile(root, child, &specs(3), &AtomicBool::new(true))
        .unwrap_err();
    assert_eq!(
        (e.code, e.stage, e.phase, e.kernels_started),
        ("R_CANCELLED", MixedStageV1::Compile, None, 0)
    );
    let mut t = MixedBuilderV1::new();
    let mut other = MixedBuilderV1::new();
    t.numeric("Saved=X; P=Z;").unwrap();
    let a = other.numeric("Saved=X; P=Z;").unwrap();
    let b = t.numeric("P=gemm_f64(H,X);").unwrap();
    let c = t.numeric("Y=X;").unwrap();
    let d = t.numeric("R=gemm_f64(V,U);").unwrap();
    let branch = MixedPieceV1::if_else(
        "P",
        "Z",
        seq([MixedPieceV1::call("step", &["K", "X"], "X").unwrap()]),
        seq([MixedPieceV1::identity()]),
    )
    .unwrap();
    let root = seq([
        a,
        MixedPieceV1::repeat("N", 2, seq([b, branch])).unwrap(),
        c,
    ]);
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([d])).unwrap();
    let e = t
        .compile(root, child, &specs(3), &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(
        (e.code, e.stage, e.start, e.end),
        ("C7_BRAND", MixedStageV1::Compile, 0, 0)
    );
    let (t, root, child) = draft();
    assert!(
        t.compile(root, child, &specs(100001), &AtomicBool::new(false))
            .is_err()
    );
    let (t, root, child) = draft();
    let mut sp = specs(3);
    sp[1] = InputSpec::dense("X", [3, 1], 8 * 1024 * 1024 + 8, true);
    assert!(
        t.compile(root, child, &sp, &AtomicBool::new(false))
            .is_err()
    );
    let (t, root, child) = draft();
    let mut sp = specs(3);
    sp[1] = InputSpec::dense("X", [3, 1], 25, true);
    assert!(
        t.compile(root, child, &sp, &AtomicBool::new(false))
            .is_err()
    );
}
// Exact public independent prereg prices, not candidate output.
fn expected_price(m: u64, p: &MixedPriceV1) -> (&'static str, &'static str, &'static str) {
    match m {
        3 => {
            assert_eq!(p.compile_work, 48080256, "compile_work");
            assert_eq!(p.compile_payload, 1034880, "compile_payload");
            assert_eq!(p.source_bytes, 53, "source_bytes");
            assert_eq!(p.source_fragments, 4, "source_fragments");
            assert_eq!(p.sites, 4, "sites");
            assert_eq!(p.input_records, 21, "input_records");
            assert_eq!(p.instructions, 23, "instructions");
            assert_eq!(p.bindings, 5, "bindings");
            assert_eq!(p.weighted_bindings, 7, "weighted_bindings");
            assert_eq!(p.blocks, 11, "blocks");
            assert_eq!(p.edges, 12, "edges");
            assert_eq!(p.maps, 76, "maps");
            assert_eq!(p.closure_limit, 15, "closure_limit");
            assert_eq!(p.closure_passes, 1, "closure_passes");
            assert_eq!(p.declared_roots, 5, "declared_roots");
            assert_eq!(p.final_slots, 8, "final_slots");
            assert_eq!(p.max_region_instructions, 8, "max_region_instructions");
            assert_eq!(p.max_ingress_bytes, 96, "max_ingress_bytes");
            assert_eq!(p.generated_bytes, 64, "generated_bytes");
            assert_eq!(
                p.legacy_payload_without_ingress, 1560,
                "legacy_payload_without_ingress"
            );
            assert_eq!(p.edge_payload, 2080, "edge_payload");
            assert_eq!(
                p.execution_metadata_payload, 6720,
                "execution_metadata_payload"
            );
            assert_eq!(p.response_metadata, 0, "response_metadata");
            assert_eq!(p.root_binding_work, 59, "root_binding_work");
            assert_eq!(p.initial_ledger_work, 20, "initial_ledger_work");
            assert_eq!(p.initial_reference_work, 20, "initial_reference_work");
            assert_eq!(p.execution_base_work, 5759, "execution_base_work");
            assert_eq!(p.execution_layout_work, 32256, "execution_layout_work");
            assert_eq!(p.execution_dispatch_work, 1152, "execution_dispatch_work");
            assert_eq!(p.execution_probe_work, 3136, "execution_probe_work");
            assert_eq!(
                p.execution_transition_work, 1344,
                "execution_transition_work"
            );
            assert_eq!(
                p.execution_instruction_work, 2176,
                "execution_instruction_work"
            );
            assert_eq!(p.execution_binding_work, 448, "execution_binding_work");
            assert_eq!(p.execution_edge_work, 8320, "execution_edge_work");
            assert_eq!(p.execution_result_work, 512, "execution_result_work");
            assert_eq!(p.source_hash_blocks, 1, "source_hash_blocks");
            assert_eq!(p.numeric_hash_blocks, 237, "numeric_hash_blocks");
            assert_eq!(p.structural_hash_blocks, 195, "structural_hash_blocks");
            assert_eq!(p.price_hash_blocks, 8, "price_hash_blocks");
            assert_eq!(p.source_hash_bytes, 53, "source_hash_bytes");
            assert_eq!(p.numeric_hash_bytes, 7496, "numeric_hash_bytes");
            assert_eq!(p.structural_hash_bytes, 12442, "structural_hash_bytes");
            assert_eq!(p.price_hash_bytes, 450, "price_hash_bytes");
            assert_eq!(p.hash_work, 48665, "hash_work");
            assert_eq!(p.admission_metadata_work, 104432, "admission_metadata_work");
            assert_eq!(p.admission_work, 153200, "admission_work");
            assert_eq!(p.execution_work, 55103, "execution_work");
            assert_eq!(p.total_work, 208303, "total_work");
            assert_eq!(p.payload_without_ingress, 10360, "payload_without_ingress");
            (
                "743c63489b9f8f800f3c5163bf03d089c2bcd9d19b7d3aa8cc568353f19518f6",
                "c4be03cb825a1c9877bc945879bbcbec33ddbd87e09f9729b927c9da54e6e2fa",
                "5d2bcdbb11c0acda54edde783c6bba9eedd89bafc430c5aae9eae5dabac9d888",
            )
        }
        128 => {
            assert_eq!(p.compile_work, 48080256, "compile_work");
            assert_eq!(p.compile_payload, 1034880, "compile_payload");
            assert_eq!(p.source_bytes, 53, "source_bytes");
            assert_eq!(p.source_fragments, 4, "source_fragments");
            assert_eq!(p.sites, 4, "sites");
            assert_eq!(p.input_records, 21, "input_records");
            assert_eq!(p.instructions, 23, "instructions");
            assert_eq!(p.bindings, 5, "bindings");
            assert_eq!(p.weighted_bindings, 7, "weighted_bindings");
            assert_eq!(p.blocks, 11, "blocks");
            assert_eq!(p.edges, 12, "edges");
            assert_eq!(p.maps, 76, "maps");
            assert_eq!(p.closure_limit, 15, "closure_limit");
            assert_eq!(p.closure_passes, 1, "closure_passes");
            assert_eq!(p.declared_roots, 5, "declared_roots");
            assert_eq!(p.final_slots, 8, "final_slots");
            assert_eq!(p.max_region_instructions, 8, "max_region_instructions");
            assert_eq!(p.max_ingress_bytes, 3096, "max_ingress_bytes");
            assert_eq!(p.generated_bytes, 2064, "generated_bytes");
            assert_eq!(
                p.legacy_payload_without_ingress, 26560,
                "legacy_payload_without_ingress"
            );
            assert_eq!(p.edge_payload, 2080, "edge_payload");
            assert_eq!(
                p.execution_metadata_payload, 6720,
                "execution_metadata_payload"
            );
            assert_eq!(p.response_metadata, 0, "response_metadata");
            assert_eq!(p.root_binding_work, 309, "root_binding_work");
            assert_eq!(p.initial_ledger_work, 20, "initial_ledger_work");
            assert_eq!(p.initial_reference_work, 20, "initial_reference_work");
            assert_eq!(p.execution_base_work, 19134, "execution_base_work");
            assert_eq!(p.execution_layout_work, 32256, "execution_layout_work");
            assert_eq!(p.execution_dispatch_work, 1152, "execution_dispatch_work");
            assert_eq!(p.execution_probe_work, 3136, "execution_probe_work");
            assert_eq!(
                p.execution_transition_work, 1344,
                "execution_transition_work"
            );
            assert_eq!(
                p.execution_instruction_work, 2176,
                "execution_instruction_work"
            );
            assert_eq!(p.execution_binding_work, 448, "execution_binding_work");
            assert_eq!(p.execution_edge_work, 8320, "execution_edge_work");
            assert_eq!(p.execution_result_work, 512, "execution_result_work");
            assert_eq!(p.source_hash_blocks, 1, "source_hash_blocks");
            assert_eq!(p.numeric_hash_blocks, 237, "numeric_hash_blocks");
            assert_eq!(p.structural_hash_blocks, 195, "structural_hash_blocks");
            assert_eq!(p.price_hash_blocks, 8, "price_hash_blocks");
            assert_eq!(p.source_hash_bytes, 53, "source_hash_bytes");
            assert_eq!(p.numeric_hash_bytes, 7496, "numeric_hash_bytes");
            assert_eq!(p.structural_hash_bytes, 12442, "structural_hash_bytes");
            assert_eq!(p.price_hash_bytes, 450, "price_hash_bytes");
            assert_eq!(p.hash_work, 48665, "hash_work");
            assert_eq!(p.admission_metadata_work, 104432, "admission_metadata_work");
            assert_eq!(p.admission_work, 153450, "admission_work");
            assert_eq!(p.execution_work, 68478, "execution_work");
            assert_eq!(p.total_work, 221928, "total_work");
            assert_eq!(p.payload_without_ingress, 35360, "payload_without_ingress");
            (
                "bbdd57092558343a44d4db2ae828f47b3772efc284bca81d8386c17bd9af1136",
                "a00e6742c0dcbd7ebd40bdd4e20f66d5a1d23829ffc68b09d0d93b501031aa1d",
                "0d766859a2bd29840fa7e51146327a5259c5f58b02db15d24227fda1ec200940",
            )
        }
        _ => panic!("unknown public shape"),
    }
}
const NUM_CASES: &[NumericCase] = &[
    NumericCase {
        m: 3,
        name: "distinct",
        shared: false,
        external: false,
        expect: [
            72, 5, 4, 6, 2, 2, 2, 2, 128, 104, 17, 167, 252, 64, 160, 64, 52,
        ],
    },
    NumericCase {
        m: 3,
        name: "shared_nz",
        shared: true,
        external: false,
        expect: [
            64, 4, 4, 6, 2, 2, 2, 2, 120, 96, 17, 167, 235, 64, 160, 64, 52,
        ],
    },
    NumericCase {
        m: 3,
        name: "external_view",
        shared: false,
        external: true,
        expect: [
            96, 5, 4, 6, 2, 2, 2, 2, 152, 128, 17, 167, 252, 64, 160, 64, 52,
        ],
    },
    NumericCase {
        m: 3,
        name: "one_call",
        shared: false,
        external: false,
        expect: [
            72, 5, 3, 5, 1, 1, 2, 2, 112, 104, 13, 129, 194, 40, 128, 40, 39,
        ],
    },
    NumericCase {
        m: 3,
        name: "equal",
        shared: false,
        external: false,
        expect: [72, 5, 2, 4, 0, 0, 2, 2, 88, 80, 9, 91, 136, 16, 96, 16, 26],
    },
    NumericCase {
        m: 3,
        name: "zero",
        shared: true,
        external: false,
        expect: [64, 4, 0, 2, 0, 0, 0, 0, 64, 64, 5, 47, 67, 0, 0, 0, 0],
    },
    NumericCase {
        m: 128,
        name: "distinct",
        shared: false,
        external: false,
        expect: [
            2072, 5, 4, 6, 2, 2, 2, 2, 4128, 3104, 17, 167, 252, 2064, 6160, 2064, 2052,
        ],
    },
    NumericCase {
        m: 128,
        name: "shared_nz",
        shared: true,
        external: false,
        expect: [
            2064, 4, 4, 6, 2, 2, 2, 2, 4120, 3096, 17, 167, 235, 2064, 6160, 2064, 2052,
        ],
    },
    NumericCase {
        m: 128,
        name: "external_view",
        shared: false,
        external: true,
        expect: [
            3096, 5, 4, 6, 2, 2, 2, 2, 5152, 4128, 17, 167, 252, 2064, 6160, 2064, 2052,
        ],
    },
    NumericCase {
        m: 128,
        name: "one_call",
        shared: false,
        external: false,
        expect: [
            2072, 5, 3, 5, 1, 1, 2, 2, 3112, 3104, 13, 129, 194, 1040, 5128, 1040, 1539,
        ],
    },
    NumericCase {
        m: 128,
        name: "equal",
        shared: false,
        external: false,
        expect: [
            2072, 5, 2, 4, 0, 0, 2, 2, 2088, 2080, 9, 91, 136, 16, 4096, 16, 1026,
        ],
    },
    NumericCase {
        m: 128,
        name: "zero",
        shared: true,
        external: false,
        expect: [2064, 4, 0, 2, 0, 0, 0, 0, 2064, 2064, 5, 47, 67, 0, 0, 0, 0],
    },
];
