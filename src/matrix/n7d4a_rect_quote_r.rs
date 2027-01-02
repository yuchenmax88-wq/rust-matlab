//! Independent literal-loop quote oracle, child qr_v1.rs.
//! Product quote must be O(1); test oracle deliberately loops the actual dimensions.
use super::*;
fn k(x: u64) -> u64 {
    x.div_ceil(256)
}
fn h(b: u64) -> u64 {
    b + 64 * (b + 9).div_ceil(64)
}
fn fprice(m: u64, n: u64, a: u64) -> (u64, u64, [u64; 9]) {
    let d = m.min(n);
    let mut q = 0;
    let mut v = 0;
    let mut t = 0;
    let mut u = 0;
    let mut dd = 0;
    let mut cc = 0;
    let mut ct = 0;
    let mut sc = 0;
    let mut ch = 0;
    for p in 0..d {
        let rows = m - p;
        let cols = n - p;
        q += cols;
        v += rows * cols;
        t += rows - 1;
        u += cols - 1;
        dd += (rows - 1) * (cols - 1);
        cc += cols * k(rows);
        ct += k(rows - 1);
        sc += (cols - 1) * k(rows);
        ch += k(rows);
    }
    let l = m * n;
    let sw = d.min(n - 1);
    let poll =
        8 + k(a) + 3 * n * k(m) + 3 * k(n) + 2 * cc + sw * k(m) + 2 * d + 2 * ct + 2 * sc + k(n);
    let work = a
        + 2 * l
        + 5 * l
        + 16 * l
        + 8 * v
        + 4 * q
        + 3 * q
        + n
        + 3 * (m + 1) * sw
        + 2 * t
        + 5 * t
        + 20 * d
        + 6 * u
        + 9 * dd
        + h(35 + 8 * l)
        + h(125 + 8 * l + 16 * n)
        + 1536
        + 64 * n
        + 64
        + n
        + poll;
    (work, poll, [q, v, t, u, dd, cc, ct, sc, ch])
}
fn sprice(m: u64, n: u64, r: u64, p: u64, b: u64) -> (u64, u64) {
    let u = r * r.saturating_sub(1) / 2;
    let t = |e| r * (e - r) + u;
    let j = |e: u64| (e - r + 1..=e).map(k).sum::<u64>();
    let poll = 8
        + k(b)
        + p * (k(m)
            + r
            + 2 * j(m)
            + 2 * k(m - r)
            + 1
            + k(n)
            + k(r)
            + r
            + (1..r).map(k).sum::<u64>()
            + r
            + 2 * j(n)
            + if r > 0 { 2 * k(n) } else { 0 });
    let work = b
        + 5 * m * p
        + 8 * m * p
        + r * p
        + p * (6 * r + 9 * t(m))
        + p * (8 * (m - r) + 4)
        + 5 * p
        + n * p
        + 8 * r * p
        + 4 * u * p
        + 5 * r * p
        + r * p
        + p * (6 * r + 9 * t(n))
        + if r > 0 { 7 * n * p } else { 0 };
    (work + n * p + p + 1536 + 64 * n + 64 + poll, poll)
}
#[test]
fn n7d4a_r_actual_rect_grouped_formula_vs_literal_tall_and_wide() {
    let c = Context::<u64>::new(QrStageV1::Factor);
    for (m, n, p) in [
        (1, 1, 1),
        (1, 100000, 2),
        (2, 3, 2),
        (3, 2, 2),
        (2, 259, 1),
        (255, 257, 3),
        (257, 255, 3),
        (256, 257, 2),
        (257, 258, 1),
        (512, 513, 1),
        (513, 512, 1),
        (3, 100000, 2),
        (100000, 3, 2),
    ] {
        let d = m.min(n);
        let a = m * n;
        let (work, poll, st) = fprice(m, n, a);
        let q = factor_ranked_price(&c, m, n, a).unwrap();
        assert_eq!((q.work, q.poll), (work, poll));
        let s = stats(&c, m, n).unwrap();
        assert_eq!([s.q, s.v, s.t, s.u, s.d, s.cc_h, s.c_t, s.sc_h, s.c_h], st);
        assert_eq!(s.c_s, (1..d).map(k).sum::<u64>());
        assert_eq!(
            (
                q.packed_bytes,
                q.tau_bytes,
                q.permutation_bytes,
                q.resident_bytes
            ),
            (8 * a, 8 * n, 8 * n, 16 * a + 16 * n)
        );
        assert_eq!(q.source_hash_bytes, 35 + 8 * a);
        assert_eq!(q.factor_hash_bytes, 125 + 8 * a + 16 * n);
        if m < n {
            assert!(factor_price(&c, m, n, a).is_err());
            assert!(solve_ranked_price(&c, [m, n, p], [a, m * p], false).is_err());
        } else {
            let old = factor_price(&c, m, n, a).unwrap();
            assert_eq!(
                q.work,
                old.work - h(old.factor_hash_bytes) + h(q.factor_hash_bytes) + n + k(n) + 64
            );
            assert_eq!(q.poll, old.poll + k(n));
        }
        for r in [0, 1, d / 2, d] {
            let (w, polls) = sprice(m, n, r, p, m * p);
            let s = solve_cod_price(&c, [m, n, r, p], [a, m * p], false).unwrap();
            let scratch = if r == 0 { m } else { m.max(n) };
            assert_eq!((s.work, s.poll), (w, polls));
            assert_eq!(
                (s.scratch_bytes, s.output_bytes, s.residual_bytes),
                (8 * scratch, 8 * n * p, 8 * p)
            );
            assert_eq!(
                s.resident_bytes,
                8 * (2 * a + 2 * n + n * r + 2 * r + m * p + scratch + n * p + p)
            );
        }
        assert!(solve_cod_price(&c, [m, n, d + 1, p], [a, m * p], false).is_err());
    }
    assert!(factor_ranked_price(&c, u64::MAX, u64::MAX, u64::MAX).is_err());
    assert!(factor_ranked_price(&c, 1, u64::MAX, u64::MAX).is_err());
    assert!(solve_cod_price(&c, [1, u64::MAX, 1, u64::MAX], [u64::MAX, u64::MAX], false).is_err());
    assert_eq!(factor_ranked_price(&c, 2, 3, 6).unwrap().work, 2876);
    assert_eq!(factor_ranked_price(&c, 2, 259, 518).unwrap().work, 74562);
    assert_eq!(
        factor_ranked_price(&c, 257, 258, 66306).unwrap().work,
        101463362
    );
}
