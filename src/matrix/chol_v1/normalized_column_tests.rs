// Public synthetic resource-contract tests. No held-out numerical fixtures.
// The borrowed scratch authority and work accounting are exercised through
// the same private hook used by future condition estimation.
use super::*;

fn genuine(n: usize, values: &[f64]) -> Packed {
    let mut c = Context::new(CholStageV1::Factor);
    let q = factor_price(&c, n as u64, values.len() as u64).unwrap();
    admit(
        &c,
        CholLimitsV1::default(),
        q.resident_bytes,
        q.work,
        q.payload_bytes,
        q.response_bytes,
    )
    .unwrap();
    let a = NativeAffine {
        owner: values,
        rows: n,
        cols: n,
        offset: 0,
        strides: [1, n as i64],
    };
    factor_kernel(&a, &q, &mut c, &mut |_, _| false).unwrap()
}
fn identity(n: usize) -> Packed {
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        a[i + i * n] = 1.0;
    }
    genuine(n, &a)
}
// Test-only forged metadata, never exposed through host/product APIs.
fn forged(n: usize, words: Vec<f64>) -> Packed {
    Packed {
        n,
        scale: 1.0,
        threshold: 32.0 * f64::EPSILON * n as f64,
        source_digest: [0; 32],
        factor_digest: [0; 32],
        words,
    }
}
fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|x| x.to_bits()).collect()
}
fn independent_price(n: u64) -> NormalizedColumnQuoteV1 {
    let q = n * (n - 1) / 2;
    let chunks = |i: u64| i.div_ceil(256);
    let c: u64 = (0..n).map(chunks).sum();
    let fields = [
        8 * q,
        8 * q,
        4 * q,
        24 * n,
        12 * n,
        8 * n,
        2 * n + 2 * c,
        n,
        chunks(n) + 2,
        512 + 64 * n,
    ];
    NormalizedColumnQuoteV1 {
        n,
        dot_arithmetic: fields[0],
        packed_term_cursor: fields[1],
        x_term_address: fields[2],
        packed_row_setup: fields[3],
        row_arithmetic: fields[4],
        x_row_address: fields[5],
        body_poll: fields[6],
        finite_check: fields[7],
        boundary_poll: fields[8],
        metadata: fields[9],
        work: fields.iter().sum(),
    }
}
fn boundary_error(
    code: &'static str,
    phase: NormalizedColumnBoundaryPhaseV1,
    checked_words: u32,
    boundary_polls: u32,
    position: (Option<u64>, Option<u64>),
    limits: (Option<u64>, Option<u64>),
) -> NormalizedColumnErrorV1 {
    NormalizedColumnErrorV1::Boundary(NormalizedColumnBoundaryErrorV1 {
        code,
        phase,
        word: position.0,
        raw_word: position.1,
        need: limits.0,
        cap: limits.1,
        progress: NormalizedColumnProgressV1 {
            checked_words,
            boundary_polls,
        },
    })
}
fn refuse(f: &Packed, x: &mut [f64], cap: u64, cut: usize, want: NormalizedColumnErrorV1) {
    let before = bits(x);
    let mut visits = 0;
    let p = x.as_ptr();
    let e = apply_normalized_column(f, x, cap, &mut |_| {
        visits += 1;
        visits == cut
    })
    .unwrap_err();
    assert_eq!(e, want);
    assert_eq!(bits(x), before);
    assert_eq!(x.as_ptr(), p);
}
#[test]
fn normalized_resource_boundary_exact() {
    use NormalizedColumnBoundaryPhaseV1::*;
    let f = identity(3);
    let q = normalized_column_price(&f).unwrap();
    assert_eq!(q, independent_price(3));
    assert_eq!(q.work, 912);
    let mut malformed = [f64::INFINITY, 2.0];
    refuse(
        &f,
        &mut malformed,
        u64::MAX,
        1,
        boundary_error("R_CANCELLED", Entry, 0, 1, (None, None), (None, None)),
    );
    refuse(
        &f,
        &mut malformed,
        u64::MAX,
        0,
        boundary_error(
            "R_A04_CHOL_NORMALIZED_SHAPE",
            Admission,
            0,
            1,
            (None, None),
            (None, None),
        ),
    );
    let malformed_f = forged(3, vec![1.0; 5]);
    assert!(!malformed_f.identity_ok());
    let quote_error = normalized_column_price(&malformed_f).unwrap_err();
    assert_eq!(quote_error.code, "R_A04_CHOL_NORMALIZED_IDENTITY");
    assert_eq!(quote_error.progress, NormalizedColumnProgressV1::default());
    refuse(
        &malformed_f,
        &mut malformed,
        u64::MAX,
        0,
        boundary_error(
            "R_A04_CHOL_NORMALIZED_IDENTITY",
            Admission,
            0,
            1,
            (None, None),
            (None, None),
        ),
    );
    let out_of_domain = forged(317, vec![1.0; 317 * 318 / 2]);
    assert!(out_of_domain.identity_ok());
    assert_eq!(
        normalized_column_price(&out_of_domain).unwrap_err().code,
        "R_A04_CHOL_NORMALIZED_SHAPE"
    );
    let mut x = [1., 2., 3.];
    for cap in [0, q.work - 1] {
        refuse(
            &f,
            &mut x,
            cap,
            0,
            boundary_error(
                "R_A04_CHOL_NORMALIZED_WORK_LIMIT",
                Admission,
                0,
                1,
                (None, None),
                (Some(q.work), Some(cap)),
            ),
        );
    }
    refuse(
        &f,
        &mut x,
        MAX_WORK + 1,
        0,
        boundary_error(
            "R_A04_CHOL_NORMALIZED_WORK_CAPABILITY",
            Admission,
            0,
            1,
            (None, None),
            (Some(MAX_WORK + 1), Some(MAX_WORK)),
        ),
    );
    for i in 0..3 {
        for w in [
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
            0x7ff8_0000_0000_1234,
            0xfff8_0000_0000_1234,
        ] {
            x = [1., 2., 3.];
            x[i] = f64::from_bits(w);
            refuse(
                &f,
                &mut x,
                q.work,
                0,
                boundary_error(
                    "R_A04_CHOL_NORMALIZED_INPUT_NONFINITE",
                    InputChunk,
                    i as u32 + 1,
                    2,
                    (Some(i as u64), Some(w)),
                    (None, None),
                ),
            );
        }
    }
    x = [1., 2., 3.];
    refuse(
        &f,
        &mut x,
        q.work,
        2,
        boundary_error(
            "R_CANCELLED",
            InputChunk,
            0,
            2,
            (Some(0), None),
            (None, None),
        ),
    );
    refuse(
        &f,
        &mut x,
        q.work,
        3,
        boundary_error("R_CANCELLED", BeforeBody, 3, 3, (None, None), (None, None)),
    );
    println!("R04A_BOUNDARY|identity,shape,priority,zero,one-short,overhard,nonfinite,cancel");
}
fn expected_body(n: u32) -> CholCountsV1 {
    let q = n * (n - 1) / 2;
    let c = (0..n).map(|i| i.div_ceil(256)).sum::<u32>();
    CholCountsV1 {
        forward_rows_completed: n,
        backward_rows_completed: n,
        arithmetic: CholArithmeticCountsV1 {
            forward_product: q,
            forward_add: q,
            forward_numerator: n,
            forward_divide: n,
            backward_product: q,
            backward_add: q,
            backward_numerator: n,
            backward_divide: n,
            ..Default::default()
        },
        polls: 2 * n + 2 * c,
        forward_term_reads: q,
        backward_term_reads: q,
        forward_cursor_advances: q,
        backward_cursor_advances: q,
        forward_x_term_reads: q,
        backward_x_term_reads: q,
        forward_diagonal_reads: n,
        backward_diagonal_reads: n,
        backward_col_retreats: n - 1,
        ..Default::default()
    }
}
fn body_schedule(n: usize) -> Vec<(CholPhaseV1, Coords, CholCountsV1)> {
    use CholPhaseV1::*;
    let mut result = Vec::new();
    let mut p = CholCountsV1::default();
    let coordinate = |i: usize, k: Option<usize>| Coords {
        row: Some(i as u64),
        rhs_col: Some(0),
        term: k.map(|x| x as u64),
        ..Default::default()
    };
    macro_rules! event {
        ($phase:expr,$i:expr,$k:expr) => {{
            p.polls += 1;
            result.push(($phase, coordinate($i, $k), p));
        }};
    }
    for i in 0..n {
        event!(ForwardRow, i, None);
        for k in (0..i).step_by(256) {
            event!(ForwardDotChunk, i, Some(k));
            let t = (i - k).min(256) as u32;
            p.forward_term_reads += t;
            p.forward_x_term_reads += t;
            p.forward_cursor_advances += t;
            p.arithmetic.forward_product += t;
            p.arithmetic.forward_add += t;
        }
        p.arithmetic.forward_numerator += 1;
        p.forward_diagonal_reads += 1;
        p.arithmetic.forward_divide += 1;
        p.forward_rows_completed += 1;
    }
    for i in (0..n).rev() {
        event!(BackwardRow, i, None);
        for k in (i + 1..n).step_by(256) {
            event!(BackwardDotChunk, i, Some(k));
            let t = (n - k).min(256) as u32;
            p.backward_term_reads += t;
            p.backward_x_term_reads += t;
            p.backward_cursor_advances += t;
            p.arithmetic.backward_product += t;
            p.arithmetic.backward_add += t;
        }
        p.arithmetic.backward_numerator += 1;
        p.backward_diagonal_reads += 1;
        p.arithmetic.backward_divide += 1;
        p.backward_rows_completed += 1;
        if i > 0 {
            p.backward_col_retreats += 1;
        }
    }
    assert_eq!(p, expected_body(n as u32));
    result
}
#[test]
fn normalized_resource_counts_and_actual_cancel() {
    for n in [1, 3, 260] {
        let f = identity(n);
        let saved = bits(&f.words);
        let digest = f.factor_digest();
        let q = normalized_column_price(&f).unwrap();
        assert_eq!(q, independent_price(n as u64));
        let v = vec![1.; n];
        let schedule = body_schedule(n);
        let complete = NormalizedColumnProgressV1 {
            checked_words: n as u32,
            boundary_polls: q.boundary_poll as u32,
        };
        for cap in [q.work, q.work + 1, MAX_WORK] {
            let mut x = v.clone();
            let p = x.as_ptr();
            let cap0 = x.capacity();
            let mut visits = 0;
            let r = apply_normalized_column(&f, &mut x, cap, &mut |event| {
                if let NormalizedColumnEventV1::Body { phase, coords } = event {
                    assert_eq!((phase, coords), (schedule[visits].0, schedule[visits].1));
                    visits += 1;
                }
                false
            })
            .unwrap();
            assert_eq!(r.reserved_work, q.work);
            assert_eq!(r.progress, complete);
            assert_eq!(r.body_counts, expected_body(n as u32));
            assert_eq!(visits, schedule.len());
            assert_eq!(x, v);
            assert_eq!(p, x.as_ptr());
            assert_eq!(cap0, x.capacity());
        }
        let cuts: Vec<usize> = if n < 10 {
            (0..schedule.len()).collect()
        } else {
            schedule
                .iter()
                .enumerate()
                .filter_map(|(i, (ph, co, _))| {
                    (co.term == Some(256)
                        || co.term == Some(257)
                        || i == 0
                        || i + 1 == schedule.len()
                        || (*ph == CholPhaseV1::BackwardRow && co.row == Some(259)))
                    .then_some(i)
                })
                .collect()
        };
        for cut in cuts {
            let mut x = v.clone();
            let mut visits = 0;
            let e = apply_normalized_column(&f, &mut x, q.work, &mut |event| {
                if matches!(event, NormalizedColumnEventV1::Body { .. }) {
                    let now = visits;
                    visits += 1;
                    now == cut
                } else {
                    false
                }
            })
            .unwrap_err();
            let (phase, coords, counts) = schedule[cut];
            let expected = CholErrorV1 {
                code: "R_CANCELLED",
                stage: CholStageV1::Solve,
                phase,
                physical_word: None,
                row: coords.row,
                col: coords.col,
                pivot: coords.pivot,
                rhs_col: coords.rhs_col,
                term: coords.term,
                operation: None,
                raw_word: None,
                mirror_raw_word: None,
                counts_prefix: counts,
                scale_so_far: None,
                threshold_bits: None,
            };
            assert_eq!(
                e,
                NormalizedColumnErrorV1::Body {
                    error: expected,
                    progress: complete
                }
            );
            assert_eq!(visits, cut + 1);
        }
        if n == 260 {
            let mut x = v.clone();
            x[258] = f64::NEG_INFINITY;
            use NormalizedColumnBoundaryPhaseV1::*;
            refuse(
                &f,
                &mut x,
                q.work,
                3,
                boundary_error(
                    "R_CANCELLED",
                    InputChunk,
                    256,
                    3,
                    (Some(256), None),
                    (None, None),
                ),
            );
            refuse(
                &f,
                &mut x,
                q.work,
                0,
                boundary_error(
                    "R_A04_CHOL_NORMALIZED_INPUT_NONFINITE",
                    InputChunk,
                    259,
                    3,
                    (Some(258), Some(f64::NEG_INFINITY.to_bits())),
                    (None, None),
                ),
            );
        }
        assert_eq!(bits(&f.words), saved);
        assert_eq!(f.factor_digest(), digest);
        println!(
            "R04A_COUNTS|n={n}|work={}|body_polls={}|boundary_polls={}",
            q.work, q.body_poll, q.boundary_poll
        );
    }
}
