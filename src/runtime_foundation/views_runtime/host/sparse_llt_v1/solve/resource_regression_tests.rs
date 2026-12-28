// Public synthetic R1 resource regression; observations use existing contracts only.
#![allow(clippy::result_large_err)]
use super::super as llt;
use super::super::super::sparse_symbolic_v1 as symbolic;
use super::*;
type A = LltSolveAllocationV1;
type P = LltSolvePhaseV1;
type K = LltSolveEventKindV1;
#[derive(Clone, Copy)]
struct ExpectedState {
    main: [u64; 17],
    forward: [u64; 12],
    backward: [u64; 12],
    groups: [u64; 15],
    requested: Option<u64>,
    actual: Option<u64>,
    scale: Option<u64>,
}
#[derive(Clone, Copy)]
struct ExpectedCut {
    event: LltSolveEventV1,
    state: ExpectedState,
}
#[derive(Clone, Copy)]
struct ExpectedQuote {
    main: [u64; 19],
    tariff: [u64; 15],
    order: SparseOrderKindV1,
}
#[derive(Clone, Copy)]
struct Input {
    matrix: &'static [u64],
    diagonal: &'static [u64],
    uniform: Option<u64>,
    order: &'static [u32],
    rotate: bool,
    rhs: &'static [u64],
    offset: u64,
    strides: [i64; 2],
}
#[derive(Clone, Copy)]
struct ExpectedResult {
    digest: [u8; 32],
    words: &'static [u64],
}
#[derive(Clone, Copy)]
struct ExpectedError {
    reason: &'static str,
    phase: P,
    coords: Co,
    group: Option<G>,
    resource: Option<Res>,
    need: Option<u64>,
    cap: Option<u64>,
    delta: Option<u64>,
    op: Option<&'static str>,
    raw: Option<u64>,
    original: Option<u64>,
}
struct ExpectedFixture {
    name: &'static str,
    quote: ExpectedQuote,
    caps: [u64; 3],
    input: Input,
    result: Option<ExpectedResult>,
    error: Option<ExpectedError>,
    final_state: ExpectedState,
    cuts: &'static [ExpectedCut],
}
include!("resource_regression_data.rs");
fn limits(f: &ExpectedFixture) -> SparseLltSolveLimitsV1 {
    SparseLltSolveLimitsV1 {
        resident_bytes: f.caps[0],
        work: f.caps[1],
        payload_bytes: f.caps[2],
    }
}
fn direction(p: LltSolveDirectionProgressV1) -> [u64; 12] {
    [
        p.row_setups_completed,
        p.product_attempts,
        p.products_completed,
        p.add_attempts,
        p.adds_completed,
        p.terms_completed,
        p.subtract_attempts,
        p.subtracts_completed,
        p.divide_attempts,
        p.divides_completed,
        p.stores,
        p.rows_completed,
    ]
}
fn state(p: &LltSolveProgressV1, s: ExpectedState, label: &str) {
    assert_eq!(
        [
            p.work,
            p.polls,
            p.factor_owner_bytes,
            p.rhs_owner_bytes,
            p.current_resident_bytes,
            p.peak_resident_bytes,
            p.reserve_requests,
            p.successful_reserves,
            p.output_capacity_bytes,
            p.physical_words_checked,
            p.normalization_attempts,
            p.normalization_completed,
            p.output_initialized,
            p.columns_completed,
            p.adoption_attempts,
            p.adoption_completed,
            p.output_adoptions
        ],
        s.main,
        "{label}: primary/owner progress"
    );
    assert_eq!(
        (
            p.requested_capacity_bytes,
            p.actual_capacity_bytes,
            p.scale_bits
        ),
        (s.requested, s.actual, s.scale),
        "{label}: capacity/scale"
    );
    assert_eq!(direction(p.forward), s.forward, "{label}: forward");
    assert_eq!(direction(p.backward), s.backward, "{label}: backward");
    assert_eq!(p.work_groups, s.groups, "{label}: exact tariff groups");
}
fn qcheck(q: SparseLltSolveQuoteV1, f: &ExpectedFixture, fac: &SparseLltFactorV1, b: &Handle) {
    let e = f.quote;
    assert_eq!(
        [
            q.n,
            q.p,
            q.f,
            q.d,
            q.q,
            q.h,
            q.factor_retained_bytes,
            q.rhs_owner_bytes,
            q.output_bytes,
            q.retained_output_bytes,
            q.metadata_bytes,
            q.resident_bytes,
            q.payload_bytes,
            q.response_bytes,
            q.fixed_nonpoll_work,
            q.explicit_polls,
            q.meter_polls_upper_bound,
            q.work_floor,
            q.work_upper_bound
        ],
        e.main,
        "{} quote",
        f.name
    );
    assert_eq!(
        [
            q.open_metadata,
            0,
            q.physical_rhs_word,
            q.allocate_output,
            q.normalize_word,
            q.forward_row_setup,
            q.forward_term,
            q.forward_cell,
            q.backward_row_setup,
            q.backward_term,
            q.backward_cell,
            q.adopt_metadata,
            q.adopt_word,
            q.adopt_build,
            q.final_metadata
        ],
        e.tariff,
        "{} quote tariff",
        f.name
    );
    assert_eq!(q.factor, fac.descriptor());
    assert_eq!(q.order, e.order);
    assert_eq!(q.hard_limits, SparseLltSolveLimitsV1::default());
    assert_eq!(q.rhs, b.array_descriptor().unwrap());
    assert_eq!(
        (
            q.rhs.rank,
            q.rhs.axes[..2].to_vec(),
            q.rhs.logical,
            q.rhs.backing_bytes,
            q.rhs.offset_elements,
            q.rhs.strides[..2].to_vec(),
            q.rhs.read_only_view
        ),
        (
            2,
            vec![q.n, q.p],
            q.q,
            q.rhs_owner_bytes,
            f.input.offset,
            f.input.strides.to_vec(),
            f.input.offset != 0
        )
    );
    let pa = if f.input.offset == 0 {
        [q.n, q.p]
    } else {
        [8, 3]
    };
    assert_eq!(
        (q.rhs.parent_rank, q.rhs.parent_axes[..2].to_vec()),
        (2, pa.to_vec())
    );
}
fn canonical_source(f: &ExpectedFixture) -> Handle {
    let n = f.quote.main[0] as usize;
    let mut ptr = vec![0];
    let mut rows = Vec::new();
    let mut bytes = Vec::new();
    for j in 0..n {
        if !f.input.matrix.is_empty() {
            for i in 0..n {
                let raw = f.input.matrix[i * n + j];
                if f64::from_bits(raw) != 0. {
                    rows.push(i as u64);
                    bytes.extend_from_slice(&raw.to_le_bytes());
                }
            }
        } else {
            rows.push(j as u64);
            let raw = f.input.uniform.unwrap_or_else(|| f.input.diagonal[j]);
            bytes.extend_from_slice(&raw.to_le_bytes());
        }
        ptr.push(rows.len() as u64);
    }
    Handle::csc_canonical(
        [n as u64, n as u64],
        ptr.into_boxed_slice().into_vec(),
        rows.into_boxed_slice().into_vec(),
        bytes.into_boxed_slice().into_vec(),
    )
    .unwrap()
}
struct ActualInput {
    fac: SparseLltFactorV1,
    rhs: Handle,
    parent: Handle,
}
fn pattern(i: usize) -> f64 {
    [1., -2., 0., -0., 2.0_f64.powi(-20), -2.0_f64.powi(20), 1.5][i % 7]
}
fn input(f: &ExpectedFixture) -> ActualInput {
    let n = f.quote.main[0];
    let p = f.quote.main[1];
    let h = f.quote.main[5];
    let a = canonical_source(f);
    let order = if !f.input.order.is_empty() {
        f.input.order.to_vec()
    } else if f.input.rotate {
        (1..n as u32).chain(std::iter::once(0)).collect()
    } else {
        (0..n as u32).collect()
    };
    let ord = if f.quote.order == SparseOrderKindV1::Provided {
        symbolic::SparseOrderV1::Provided(&order)
    } else {
        symbolic::SparseOrderV1::Natural
    };
    let (plan, _) = symbolic::analyze(
        &a,
        ord,
        symbolic::SparseSymbolicLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    let (fac, _) = llt::factor(
        &plan,
        &a,
        llt::SparseLltLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(
        fac.descriptor().retained_factor_bytes,
        f.quote.main[6],
        "{} factor source full owner",
        f.name
    );
    let vals: Vec<_> = if f.input.rhs.is_empty() {
        (0..h as usize).map(pattern).collect()
    } else {
        f.input.rhs.iter().map(|v| f64::from_bits(*v)).collect()
    };
    let axes = if f.input.offset == 0 { [n, p] } else { [8, 3] };
    let parent = Handle::dense_f64_nd(&axes, vals.into_boxed_slice().into_vec()).unwrap();
    let rhs = if f.input.offset == 0 {
        parent.clone()
    } else {
        parent
            .slice_nd(1, 5, 3, -2)
            .unwrap()
            .slice_nd(2, 3, 2, -1)
            .unwrap()
    };
    ActualInput { fac, rhs, parent }
}
fn quote(f: &ExpectedFixture, inp: &ActualInput) {
    let q = solve_quote(&inp.fac, &inp.rhs).unwrap();
    qcheck(q, f, &inp.fac, &inp.rhs);
}
fn plan_pointers(p: &symbolic::SparseSymbolicPlanV1) -> [*const u32; 7] {
    let a = p.numeric_authority();
    [
        a.source_ptr.as_ptr(),
        a.source_rows.as_ptr(),
        a.p.as_ptr(),
        a.q.as_ptr(),
        a.lptr.as_ptr(),
        a.lrows.as_ptr(),
        a.incident_ptr.as_ptr(),
    ]
}
type Actual = Result<(Handle, SparseLltSolveReceiptV1), SparseLltSolveErrorV1>;
fn trace(f: &ExpectedFixture, inp: &ActualInput, cut: Option<u64>) -> Actual {
    let a = &inp.fac.0.source;
    let plan = &inp.fac.0.plan;
    let pp = plan_pointers(plan);
    let Value::Dense(parent) = inp.parent.0.as_ref() else {
        unreachable!()
    };
    let counts = || {
        [
            Arc::strong_count(&inp.fac.0),
            Arc::strong_count(&a.0),
            Arc::strong_count(&inp.rhs.0),
            Arc::strong_count(parent),
        ]
    };
    let before = counts();
    let src = a.as_csc().unwrap();
    let srcptr = (
        src.0.as_ptr(),
        src.1.as_ptr(),
        src.2.as_ptr(),
        inp.fac.0.values.as_ptr(),
    );
    let rhs = inp.rhs.0.array_backing(Policy::default()).unwrap().0;
    let rhsptr = rhs.as_ptr();
    let mut next = 0;
    let mut canceled = None;
    let result = solve_with_probe(&inp.fac, &inp.rhs, limits(f), &mut |e, p| {
        assert_eq!(counts(), before, "{} owner clone in callback", f.name);
        if next < f.cuts.len() && f.cuts[next].state.main[1] == p.polls {
            let x = f.cuts[next];
            assert_eq!(e, x.event, "{} exact callback {}", f.name, p.polls);
            state(p, x.state, f.name);
            next += 1;
        }
        if cut == Some(p.polls - 1) {
            canceled = Some((e, *p));
            true
        } else {
            false
        }
    });
    if let Some((ev, p)) = canceled {
        let e = result.as_ref().unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.phase, e.event, e.coords, e.progress),
            (
                "R_CANCELLED",
                LltSolveStageV1::Solve,
                ev.phase,
                Some(ev),
                ev.coords,
                p
            )
        );
    } else {
        assert_eq!(next, f.cuts.len(), "{} missing expected cuts", f.name);
    }
    assert_eq!(counts(), before, "{} owner clone on return", f.name);
    let src = a.as_csc().unwrap();
    assert_eq!(
        (
            src.0.as_ptr(),
            src.1.as_ptr(),
            src.2.as_ptr(),
            inp.fac.0.values.as_ptr()
        ),
        srcptr
    );
    assert_eq!(
        inp.rhs
            .0
            .array_backing(Policy::default())
            .unwrap()
            .0
            .as_ptr(),
        rhsptr
    );
    assert_eq!(plan_pointers(plan), pp);
    result
}
fn verify_success(f: &ExpectedFixture, inp: &ActualInput, r: Actual) -> Handle {
    let (x, receipt) = r.unwrap();
    let ex = f.result.unwrap();
    state(&receipt.progress, f.final_state, f.name);
    qcheck(receipt.quote, f, &inp.fac, &inp.rhs);
    let v = x.array_f64_span().unwrap();
    assert_ne!(
        v.as_ptr(),
        inp.rhs
            .0
            .array_backing(Policy::default())
            .unwrap()
            .0
            .as_ptr()
    );
    assert_ne!(v.as_ptr(), inp.fac.0.values.as_ptr());
    assert_eq!(
        crate::content_digest::sha256_f64_le(v).unwrap(),
        ex.digest,
        "{} output raw digest",
        f.name
    );
    if !ex.words.is_empty() {
        assert_eq!(
            v.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            ex.words,
            "{} output words",
            f.name
        );
    }
    assert_eq!(x.array_descriptor().unwrap().backing_bytes, f.quote.main[8]);
    x
}
fn verify_failure(f: &ExpectedFixture, r: Actual) {
    let e = r.unwrap_err();
    let x = f.error.unwrap();
    let s = f.final_state;
    assert_eq!(
        (
            e.code,
            e.stage,
            e.phase,
            e.event,
            e.group,
            e.resource,
            e.need,
            e.cap,
            e.requested_delta,
            e.operation,
            e.raw_word,
            e.original_raw_word
        ),
        (
            format!("R_A04_SPLLTS_{}", x.reason).as_str(),
            LltSolveStageV1::Solve,
            x.phase,
            None,
            x.group,
            x.resource,
            x.need,
            x.cap,
            x.delta,
            x.op,
            x.raw,
            x.original
        ),
        "{} error",
        f.name
    );
    // Compare all independently known paid coordinates; additional actual validated metadata can be present.
    macro_rules! known{($($id:ident),*)=>{$(if x.coords.$id.is_some(){assert_eq!(e.coords.$id,x.coords.$id,"{} coordinate {}",f.name,stringify!($id));})*};}
    known!(
        rhs,
        physical_word,
        original_row,
        permuted_row,
        prior_row,
        term_slot,
        csc_slot,
        output_word
    );
    state(&e.progress, s, f.name);
}
fn base(f: &ExpectedFixture) -> bool {
    ![
        "-exact",
        "-resident-1",
        "-payload-1",
        "-work-1",
        "-floor-1",
        "-hard-all",
        "-hard-work",
        "-hard-payload",
        "-all-zero",
    ]
    .iter()
    .any(|s| f.name.ends_with(s))
}
fn verify(f: &ExpectedFixture, inp: &ActualInput, r: Actual) -> Option<Handle> {
    if f.result.is_some() {
        Some(verify_success(f, inp, r))
    } else {
        verify_failure(f, r);
        None
    }
}
#[test]
fn solve_resource_public_tiny_all_cuts() {
    for f in SMALL.iter().filter(|f| base(f)) {
        let inp = input(f);
        quote(f, &inp);
        let original = inp
            .rhs
            .0
            .array_backing(Policy::default())
            .unwrap()
            .0
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>();
        let source_raw = inp.fac.0.source.as_csc().unwrap().2.to_vec();
        let factor_raw = inp
            .fac
            .0
            .values
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>();
        let x = verify(f, &inp, trace(f, &inp, None));
        for cut in f.cuts {
            assert_eq!(
                trace(f, &inp, Some(cut.state.main[1] - 1))
                    .unwrap_err()
                    .code,
                "R_CANCELLED"
            );
            let y = verify(f, &inp, trace(f, &inp, None));
            if let Some(x) = &x {
                assert!(!x.same_handle(y.as_ref().unwrap()));
            }
        }
        assert_eq!(
            inp.rhs
                .0
                .array_backing(Policy::default())
                .unwrap()
                .0
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            original
        );
        assert_eq!(inp.fac.0.source.as_csc().unwrap().2, source_raw);
        assert_eq!(
            inp.fac
                .0
                .values
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            factor_raw
        );
    }
}
#[test]
fn solve_resource_public_caps() {
    for f in SMALL.iter().filter(|f| !base(f)) {
        let inp = input(f);
        quote(f, &inp);
        verify(f, &inp, trace(f, &inp, None));
    }
}
#[test]
fn solve_resource_public_large() {
    for f in LARGE {
        let inp = input(f);
        quote(f, &inp);
        let x = verify(f, &inp, trace(f, &inp, None));
        if base(f) {
            for cut in f.cuts {
                assert_eq!(
                    trace(f, &inp, Some(cut.state.main[1] - 1))
                        .unwrap_err()
                        .code,
                    "R_CANCELLED"
                );
            }
            let y = verify(f, &inp, trace(f, &inp, None));
            assert!(x.is_some() && y.is_some());
            assert!(!x.unwrap().same_handle(&y.unwrap()));
        }
    }
}
#[test]
fn solve_resource_public_ownership_revision_type() {
    let f = SMALL.iter().find(|x| x.name == "scalar1").unwrap();
    let inp = input(f);
    let x = verify_success(f, &inp, trace(f, &inp, None));
    let y = verify_success(f, &inp, trace(f, &inp, None));
    assert!(!x.same_handle(&y));
    let fweak = Arc::downgrade(&inp.fac.0);
    let aweak = Arc::downgrade(&inp.fac.0.source.0);
    let rweak = Arc::downgrade(&inp.rhs.0);
    let Value::Dense(parent) = inp.parent.0.as_ref() else {
        unreachable!()
    };
    let denseweak = Arc::downgrade(parent);
    let xweak = Arc::downgrade(&x.0);
    let Value::Dense(inner) = x.0.as_ref() else {
        unreachable!()
    };
    let xinner = Arc::downgrade(inner);
    let b = Handle::dense_f64_nd(&[1, 1], vec![2.]).unwrap();
    let new_a =
        Handle::csc_canonical([1, 1], vec![0, 1], vec![0], 2.0_f64.to_le_bytes().to_vec()).unwrap();
    let (new_fac, _) = llt::factor(
        &inp.fac.0.plan,
        &new_a,
        llt::SparseLltLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_ne!(
        new_fac.descriptor().source_digest,
        inp.fac.descriptor().source_digest
    );
    assert_ne!(
        new_fac.descriptor().factor_digest,
        inp.fac.descriptor().factor_digest
    );
    let (v, _) = solve(&new_fac, &b, Default::default(), &AtomicBool::new(false)).unwrap();
    assert_eq!(v.array_f64_span().unwrap(), &[1.]);
    let (v, _) = solve(&inp.fac, &b, Default::default(), &AtomicBool::new(false)).unwrap();
    assert_eq!(v.array_f64_span().unwrap(), &[2.]);
    drop(new_fac);
    drop(new_a);
    for (wrong, code) in [
        (
            Handle::dense_f64_nd(&[2, 1], vec![1., 2.]).unwrap(),
            "R_A04_SPLLTS_SHAPE",
        ),
        (
            Handle::dense_f64_nd(&[1], vec![1.]).unwrap(),
            "R_A04_SPLLTS_SHAPE",
        ),
        (
            Handle::dense_f64_nd(&[1, 1, 1], vec![1.]).unwrap(),
            "R_A04_SPLLTS_SHAPE",
        ),
        (inp.fac.0.source.clone(), "R_A04_SPLLTS_TYPE"),
    ] {
        let q = solve_quote(&inp.fac, &wrong).unwrap_err();
        assert_eq!(
            (q.code, q.stage, q.phase, q.progress.work, q.progress.polls),
            (code, LltSolveStageV1::Quote, P::Admission, 0, 0)
        );
        let e = solve(
            &inp.fac,
            &wrong,
            Default::default(),
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.phase, e.progress.work, e.progress.polls),
            (code, LltSolveStageV1::Solve, P::Admission, 0, 1)
        );
        let e = solve(
            &inp.fac,
            &wrong,
            SparseLltSolveLimitsV1 {
                resident_bytes: u64::MAX,
                work: u64::MAX,
                payload_bytes: u64::MAX,
            },
            &AtomicBool::new(true),
        )
        .unwrap_err();
        assert_eq!(e.code, "R_CANCELLED");
    }
    drop(inp);
    assert!(fweak.upgrade().is_none());
    assert!(aweak.upgrade().is_none());
    assert!(rweak.upgrade().is_none());
    assert!(denseweak.upgrade().is_none());
    drop(y);
    assert_eq!(x.array_f64_span().unwrap(), &[1.5]);
    drop(x);
    assert!(xweak.upgrade().is_none());
    assert!(xinner.upgrade().is_none());
}
