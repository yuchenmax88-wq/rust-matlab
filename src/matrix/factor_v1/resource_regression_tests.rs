// Independent public synthetic resource contract regression.
// No held-out vectors, runtime observers or production authority constructors.
// Malformed authority exists only as a local private unit-test fixture.
use super::*;

const DIRECTIONS: [NormalizedLuDirectionV1; 2] = [
    NormalizedLuDirectionV1::Inverse,
    NormalizedLuDirectionV1::TransposeInverse,
];
fn factor(a: &Affine<'_>) -> Packed {
    let mut ctx = Context::new(LuStageV1::Factor);
    let price = factor_price(&ctx, a.rows as u64, a.owner.len() as u64).unwrap();
    assert!(price.work <= MAX_WORK);
    assert!(price.resident_bytes <= MAX_RESIDENT);
    assert!(price.payload_bytes <= MAX_PAYLOAD);
    let result = factor_kernel(a, &price, &mut ctx, &mut |_, _| false).unwrap();
    assert_eq!(price.source_retained_full_bytes, a.owner.len() as u64 * 8);
    let LuCountsPrefixV1::Factor(counts) = ctx.counts else {
        unreachable!()
    };
    assert_eq!(counts.full_source_scan_words, a.owner.len() as u64);
    assert_eq!(counts.packed_capacity_bytes, price.packed_bytes);
    assert_eq!(counts.pivot_capacity_bytes, price.pivot_bytes);
    result
}
fn dense(a: &[f64], n: usize) -> Packed {
    factor(&Affine {
        owner: a,
        rows: n,
        cols: n,
        offset: 0,
        strides: [1, n as i64],
    })
}
fn bitvec(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}
type PackedSnapshot = (
    usize,
    usize,
    [u8; 32],
    [u8; 32],
    u64,
    u64,
    Vec<u64>,
    Vec<u64>,
);
fn snapshot(p: &Packed) -> PackedSnapshot {
    (
        p.words.as_ptr() as usize,
        p.pivots.as_ptr() as usize,
        p.source_digest,
        p.factor_digest,
        p.scale.to_bits(),
        p.eps.to_bits(),
        bitvec(&p.words),
        p.pivots.clone(),
    )
}
fn quote(f: &Packed, d: NormalizedLuDirectionV1) -> NormalizedLuColumnQuoteV1 {
    let q = normalized_lu_column_price(f, d).unwrap();
    let n = f.n as u64;
    let t = n * (n - 1) / 2;
    let c = n.div_ceil(256);
    assert_eq!(
        q,
        NormalizedLuColumnQuoteV1 {
            direction: d,
            n,
            pivot_metadata: 8 * n,
            swap_max: 3 * n,
            history_math: 4 * t,
            history_access: 12 * t,
            upper_dot_math: 4 * t,
            upper_dot_access: 12 * t,
            upper_cell_math: 4 * n,
            upper_cell_access: 12 * n,
            index_setup: 8 * n,
            body_poll: 2 * n,
            finite_check: n,
            boundary_poll: c + 3,
            metadata: 1024 + 64 * n,
            work: 32 * t + 102 * n + c + 1027
        }
    );
    q
}
fn trace(
    f: &Packed,
    d: NormalizedLuDirectionV1,
    x: &mut [f64],
    cap: u64,
    cut: Option<usize>,
) -> (
    Result<NormalizedLuColumnReceiptV1, NormalizedLuColumnErrorV1>,
    Vec<NormalizedLuColumnEventV1>,
) {
    let mut events = Vec::new();
    let ptr = x.as_ptr();
    let len = x.len();
    let res = apply_normalized_lu_column(f, d, x, cap, &mut |e| {
        let cancel = cut == Some(events.len());
        events.push(e);
        cancel
    });
    assert_eq!((x.as_ptr(), x.len()), (ptr, len));
    (res, events)
}
type Event = NormalizedLuColumnEventV1;
type Boundary = NormalizedLuBoundaryPhaseV1;
fn events(n: usize, d: NormalizedLuDirectionV1) -> Vec<Event> {
    let mut e = vec![Event::Entry, Event::Admitted];
    for s in (0..n).step_by(256) {
        e.push(Event::InputChunk { start: s as u64 });
    }
    e.push(Event::BeforeBody);
    match d {
        NormalizedLuDirectionV1::Inverse => {
            for k in 0..n {
                e.push(Event::InverseBody {
                    phase: LuPhaseV1::ForwardPivot,
                    coords: Coords {
                        rhs_col: Some(0),
                        pivot: Some(k as u64),
                        ..Coords::default()
                    },
                });
            }
            for i in (0..n).rev() {
                e.push(Event::InverseBody {
                    phase: LuPhaseV1::BackRow,
                    coords: Coords {
                        row: Some(i as u64),
                        rhs_col: Some(0),
                        ..Coords::default()
                    },
                });
            }
        }
        NormalizedLuDirectionV1::TransposeInverse => {
            for i in 0..n {
                e.push(Event::TransposeBody {
                    phase: LuTransposePhaseV1::UpperTransposeRow,
                    coords: Coords {
                        row: Some(i as u64),
                        rhs_col: Some(0),
                        ..Coords::default()
                    },
                });
            }
            for k in (0..n).rev() {
                e.push(Event::TransposeBody {
                    phase: LuTransposePhaseV1::ReverseHistoryPivot,
                    coords: Coords {
                        pivot: Some(k as u64),
                        rhs_col: Some(0),
                        ..Coords::default()
                    },
                });
            }
        }
    }
    e
}
fn boundary(
    d: NormalizedLuDirectionV1,
    code: &'static str,
    phase: Boundary,
    checked: u64,
    polls: u64,
) -> NormalizedLuBoundaryErrorV1 {
    NormalizedLuBoundaryErrorV1 {
        direction: d,
        code,
        phase,
        word: None,
        raw_word: None,
        need: None,
        cap: None,
        progress: NormalizedLuColumnProgressV1 {
            checked_words: checked,
            boundary_polls: polls,
        },
    }
}
fn equal_boundary(
    res: Result<NormalizedLuColumnReceiptV1, NormalizedLuColumnErrorV1>,
    expected: NormalizedLuBoundaryErrorV1,
) {
    assert_eq!(
        res.unwrap_err(),
        NormalizedLuColumnErrorV1::Boundary(expected)
    );
}
fn inverse_prefix(n: u64, piv: &[u64], f: u64, b: u64, polls: u64) -> LuSolveCountsV1 {
    let ft = f * (n - 1) - f * f.saturating_sub(1) / 2;
    let bt = b * b.saturating_sub(1) / 2;
    LuSolveCountsV1 {
        forward_pivots_completed: f,
        forward_row_swaps: piv
            .iter()
            .take(f as usize)
            .enumerate()
            .filter(|(k, p)| **p != *k as u64)
            .count() as u64,
        forward_products: ft,
        forward_subtractions: ft,
        back_products: bt,
        back_adds: bt,
        back_numerator_subtractions: b,
        back_divisions: b,
        back_rows_completed: b,
        polls,
        ..LuSolveCountsV1::default()
    }
}
fn trans_prefix(n: u64, piv: &[u64], u: u64, r: u64, polls: u64) -> LuTransposeCountsV1 {
    let ut = u * u.saturating_sub(1) / 2;
    let ht = r * r.saturating_sub(1) / 2;
    LuTransposeCountsV1 {
        upper_products: ut,
        upper_adds: ut,
        upper_numerator_subtractions: u,
        upper_divisions: u,
        upper_rows_completed: u,
        reverse_pivot_reads: r,
        history_products: ht,
        history_subtractions: ht,
        reverse_row_swaps: piv
            .iter()
            .enumerate()
            .skip((n - r) as usize)
            .filter(|(k, p)| **p != *k as u64)
            .count() as u64,
        reverse_pivots_completed: r,
        polls,
    }
}
fn audit(f: &Packed, input: &[f64], d: NormalizedLuDirectionV1) {
    let saved = snapshot(f);
    let q = quote(f, d);
    let n = f.n as u64;
    let c = n.div_ceil(256);
    let bp = c + 3;
    let expected = events(f.n, d);
    let mut x = input.to_vec();
    let (r, t) = trace(f, d, &mut x, q.work, None);
    let receipt = r.unwrap();
    assert_eq!(t, expected);
    let body = match d {
        NormalizedLuDirectionV1::Inverse => {
            NormalizedLuBodyCountsV1::Inverse(inverse_prefix(n, &f.pivots, n, n, 2 * n))
        }
        NormalizedLuDirectionV1::TransposeInverse => {
            NormalizedLuBodyCountsV1::TransposeInverse(trans_prefix(n, &f.pivots, n, n, 2 * n))
        }
    };
    let progress = NormalizedLuColumnProgressV1 {
        checked_words: n,
        boundary_polls: bp,
    };
    assert_eq!(
        receipt,
        NormalizedLuColumnReceiptV1 {
            direction: d,
            reserved_work: q.work,
            progress,
            body_counts: body
        }
    );
    let good = bitvec(&x);
    for cut in 0..expected.len() {
        let mut x = input.to_vec();
        let (r, t) = trace(f, d, &mut x, q.work, Some(cut));
        assert_eq!(t, &expected[..=cut]);
        let e = expected[cut];
        match e {
            Event::Entry | Event::Admitted | Event::InputChunk { .. } | Event::BeforeBody => {
                let (ph, checked, word) = match e {
                    Event::Entry => (Boundary::Entry, 0, None),
                    Event::Admitted => (Boundary::Admitted, 0, None),
                    Event::InputChunk { start } => (Boundary::InputChunk, start, Some(start)),
                    Event::BeforeBody => (Boundary::BeforeBody, n, None),
                    _ => unreachable!(),
                };
                let mut err = boundary(d, "R_CANCELLED", ph, checked, cut as u64 + 1);
                err.word = word;
                equal_boundary(r, err);
                assert_eq!(bitvec(&x), bitvec(input));
            }
            Event::InverseBody { phase, coords } => {
                let k = cut as u64 - bp;
                let counts = inverse_prefix(n, &f.pivots, k.min(n), k.saturating_sub(n), k + 1);
                let error = LuErrorV1 {
                    code: "R_CANCELLED",
                    stage: LuStageV1::Solve,
                    phase,
                    physical_word: coords.physical_word,
                    row: coords.row,
                    col: coords.col,
                    pivot: coords.pivot,
                    rhs_col: coords.rhs_col,
                    term: coords.term,
                    operation: None,
                    raw_word: None,
                    counts_prefix: LuCountsPrefixV1::Solve(counts),
                };
                assert_eq!(
                    r.unwrap_err(),
                    NormalizedLuColumnErrorV1::InverseBody { error, progress }
                );
            }
            Event::TransposeBody { phase, coords } => {
                let k = cut as u64 - bp;
                let error = LuTransposeErrorV1 {
                    code: "R_CANCELLED",
                    phase,
                    row: coords.row,
                    pivot: coords.pivot,
                    rhs_col: coords.rhs_col,
                    term: coords.term,
                    operation: None,
                    raw_word: None,
                    counts_prefix: trans_prefix(n, &f.pivots, k.min(n), k.saturating_sub(n), k + 1),
                };
                assert_eq!(
                    r.unwrap_err(),
                    NormalizedLuColumnErrorV1::TransposeBody { error, progress }
                );
            }
        }
        assert_eq!(snapshot(f), saved);
        let mut retry = input.to_vec();
        let (rr, tt) = trace(f, d, &mut retry, q.work, None);
        assert_eq!(rr.unwrap(), receipt);
        assert_eq!(tt, expected);
        assert_eq!(bitvec(&retry), good);
    }
    for cap in [0, q.work - 1, MAX_WORK + 1] {
        let mut x = input.to_vec();
        x[0] = f64::NAN;
        let bits = bitvec(&x);
        let (r, t) = trace(f, d, &mut x, cap, None);
        assert_eq!(t, [Event::Entry]);
        let hard = cap > MAX_WORK;
        let mut e = boundary(
            d,
            if hard {
                "R_A04_LU_NORMALIZED_WORK_CAPABILITY"
            } else {
                "R_A04_LU_NORMALIZED_WORK_LIMIT"
            },
            Boundary::Admission,
            0,
            1,
        );
        e.need = Some(if hard { cap } else { q.work });
        e.cap = Some(if hard { MAX_WORK } else { cap });
        equal_boundary(r, e);
        assert_eq!(bitvec(&x), bits);
    }
    let (r, t) = trace(f, d, &mut [], MAX_WORK + 1, None);
    assert_eq!(t, [Event::Entry]);
    equal_boundary(
        r,
        boundary(d, "R_A04_LU_NORMALIZED_SHAPE", Boundary::Admission, 0, 1),
    );
    let (r, t) = trace(f, d, &mut [], MAX_WORK + 1, Some(0));
    assert_eq!(t, [Event::Entry]);
    equal_boundary(r, boundary(d, "R_CANCELLED", Boundary::Entry, 0, 1));
    for i in 0..input.len() {
        let mut x = input.to_vec();
        x[i] = f64::from_bits(0x7ff8000000001234);
        let bits = bitvec(&x);
        let (r, t) = trace(f, d, &mut x, q.work, None);
        let polls = 3 + i as u64 / 256;
        assert_eq!(t.len() as u64, polls);
        let mut e = boundary(
            d,
            "R_A04_LU_NORMALIZED_INPUT_NONFINITE",
            Boundary::InputChunk,
            i as u64 + 1,
            polls,
        );
        e.word = Some(i as u64);
        e.raw_word = Some(bits[i]);
        equal_boundary(r, e);
        assert_eq!(bitvec(&x), bits);
    }
    assert_eq!(snapshot(f), saved);
}
#[test]
fn public_lu_normalized_all_tiny_prefixes_and_quotes() {
    let scalar = dense(&[f64::from_bits(1)], 1);
    let a = [
        0., 1., 3., 2., 2., 0., 1., 5., 1., 4., 1., 0., 1., -1., 2., 1.,
    ];
    let p = dense(&a, 4);
    assert_eq!(p.pivots, [2, 3, 3, 3]);
    for d in DIRECTIONS {
        audit(&scalar, &[-0.], d);
        audit(&p, &[1., -2., 3., 1.], d);
    }
}
#[test]
fn public_lu_normalized_invalid_metadata_and_pivot_read() {
    for d in DIRECTIONS {
        let mut f = dense(&[1., 0., 0., 1.], 2);
        f.scale = 0.;
        let mut e = boundary(d, "R_A04_LU_NORMALIZED_IDENTITY", Boundary::Admission, 0, 0);
        assert_eq!(normalized_lu_column_price(&f, d).unwrap_err(), e);
        let (r, t) = trace(&f, d, &mut [], MAX_WORK + 1, None);
        assert_eq!(t, [Event::Entry]);
        e.progress.boundary_polls = 1;
        equal_boundary(r, e);
        // A=[[1,0],[.5,1]]; normalized U^T is identity, reverse k=1
        // is a harmless no-op, reverse k=0 has a real historical subtraction.
        let mut f = dense(&[1., 0.5, 0., 1.], 2);
        assert_eq!(f.words[2], 0.5);
        f.pivots[0] = 2; // private test-only malformed value, identity metadata still exact.
        let q = quote(&f, d);
        let mut x = [1., -2.];
        let (r, t) = trace(&f, d, &mut x, q.work, None);
        assert_eq!(bitvec(&x), bitvec(&[1., -2.]));
        let progress = NormalizedLuColumnProgressV1 {
            checked_words: 2,
            boundary_polls: 4,
        };
        match d {
            NormalizedLuDirectionV1::Inverse => {
                assert_eq!(t.len(), 5);
                let error = LuErrorV1 {
                    code: "R_A04_FACTOR_IDENTITY",
                    stage: LuStageV1::Solve,
                    phase: LuPhaseV1::ForwardPivot,
                    physical_word: None,
                    row: Some(0),
                    col: None,
                    pivot: Some(0),
                    rhs_col: Some(0),
                    term: None,
                    operation: None,
                    raw_word: None,
                    counts_prefix: LuCountsPrefixV1::Solve(LuSolveCountsV1 {
                        polls: 1,
                        ..Default::default()
                    }),
                };
                assert_eq!(
                    r.unwrap_err(),
                    NormalizedLuColumnErrorV1::InverseBody { error, progress }
                );
            }
            NormalizedLuDirectionV1::TransposeInverse => {
                assert_eq!(t.len(), 8);
                let mut counts = trans_prefix(2, &f.pivots, 2, 1, 4);
                counts.reverse_pivot_reads = 2;
                let error = LuTransposeErrorV1 {
                    code: "R_A04_FACTOR_IDENTITY",
                    phase: LuTransposePhaseV1::ReverseHistoryPivot,
                    row: Some(0),
                    pivot: Some(0),
                    rhs_col: Some(0),
                    term: None,
                    operation: None,
                    raw_word: None,
                    counts_prefix: counts,
                };
                assert_eq!(
                    r.unwrap_err(),
                    NormalizedLuColumnErrorV1::TransposeBody { error, progress }
                );
            }
        }
    }
}
#[test]
fn public_lu_normalized_second_finite_chunk() {
    for n in [260usize, 261] {
        let mut a = vec![0.; n * n];
        for (i, col) in a.chunks_exact_mut(n).enumerate() {
            col[i] = 1.;
        }
        let f = dense(&a, n);
        let saved = snapshot(&f);
        for d in DIRECTIONS {
            let q = quote(&f, d);
            let mut x = vec![1.; n];
            x[256] = f64::INFINITY;
            let bits = bitvec(&x);
            let (r, t) = trace(&f, d, &mut x, q.work, Some(3));
            assert_eq!(
                t,
                [
                    Event::Entry,
                    Event::Admitted,
                    Event::InputChunk { start: 0 },
                    Event::InputChunk { start: 256 }
                ]
            );
            let mut e = boundary(d, "R_CANCELLED", Boundary::InputChunk, 256, 4);
            e.word = Some(256);
            equal_boundary(r, e);
            assert_eq!(bitvec(&x), bits);
            let (r, t) = trace(&f, d, &mut x, q.work, None);
            assert_eq!(t.len(), 4);
            let mut e = boundary(
                d,
                "R_A04_LU_NORMALIZED_INPUT_NONFINITE",
                Boundary::InputChunk,
                257,
                4,
            );
            e.word = Some(256);
            e.raw_word = Some(f64::INFINITY.to_bits());
            equal_boundary(r, e);
            assert_eq!(bitvec(&x), bits);
            x[256] = 1.;
            let (r, t) = trace(&f, d, &mut x, q.work, None);
            assert_eq!(
                r.unwrap().progress,
                NormalizedLuColumnProgressV1 {
                    checked_words: n as u64,
                    boundary_polls: 5
                }
            );
            assert_eq!(t, events(n, d));
            assert_eq!(x, vec![1.; n]);
        }
        assert_eq!(snapshot(&f), saved);
    }
}
#[test]
fn public_lu_normalized_old_direct_multirhs() {
    let mut a = vec![2_f64.powi(80); 49];
    let visible = [
        0., 1., 3., 2., 2., 0., 1., 5., 1., 4., 1., 0., 1., -1., 2., 1.,
    ];
    // 4x4 reversed strides within 7x7 owner, hidden finite poison.
    for (j, column) in visible.as_chunks::<4>().0.iter().enumerate() {
        for (i, &value) in column.iter().enumerate() {
            a[(6 - 2 * j) * 7 + (6 - 2 * i)] = value;
        }
    }
    let src = Affine {
        owner: &a,
        rows: 4,
        cols: 4,
        offset: 48,
        strides: [-2, -14],
    };
    let f = factor(&src);
    let saved = snapshot(&f);
    let a_before = bitvec(&a);
    let input = [1., -2., 3., 1., -0., 3., 1., -5.];
    let b: Vec<_> = input.iter().map(|v| v * f.scale).collect();
    let rhs = Affine {
        owner: &b,
        rows: 4,
        cols: 2,
        offset: 0,
        strides: [1, 4],
    };
    let mut ctx = Context::new(LuStageV1::Solve);
    let quote_old = solve_price(&ctx, 4, 2, 49, 8, false).unwrap();
    let mut old_events = Vec::new();
    let old = solve_kernel(&f, &rhs, &quote_old, &mut ctx, &mut |p, c| {
        old_events.push((p, c));
        false
    })
    .unwrap();
    let positions: Vec<_> = old_events
        .iter()
        .filter(|(p, _)| matches!(p, LuPhaseV1::ForwardPivot | LuPhaseV1::BackRow))
        .collect();
    assert_eq!(positions.len(), 16);
    for (i, (phase, coords)) in positions.into_iter().enumerate() {
        assert_eq!(
            (*phase, coords.rhs_col),
            (
                if i < 8 {
                    LuPhaseV1::ForwardPivot
                } else {
                    LuPhaseV1::BackRow
                },
                Some((i % 8 / 4) as u64)
            )
        );
    }
    for j in 0..2 {
        let d = NormalizedLuDirectionV1::Inverse;
        let q = quote(&f, d);
        let mut x = input[j * 4..j * 4 + 4].to_vec();
        let (r, _) = trace(&f, d, &mut x, q.work, None);
        r.unwrap();
        assert_eq!(bitvec(&x), bitvec(&old[j * 4..j * 4 + 4]));
    }
    assert_eq!(snapshot(&f), saved);
    assert_eq!(bitvec(&a), a_before);
}
