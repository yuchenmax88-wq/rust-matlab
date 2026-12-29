//! Narrow native experimental FMA backend. Owns no storage or ledger.
#![forbid(unsafe_code)]
#![allow(clippy::too_many_arguments)] // Checked matrix/rectangle and borrowed lanes; no hidden state.
use pulp::{Arch, Simd, WithSimd};
#[derive(Clone, Copy)]
pub struct TilePlan {
    pub m: usize,
    pub k: usize,
    pub n: usize,
}
pub trait TileKernel {
    fn tile(self, p: TilePlan, a: &[f64], b: &[f64], c: &mut [f64], o: [usize; 3], e: [usize; 3]);
    fn short<const NK: usize, const NJ: usize>(
        self,
        p: TilePlan,
        a: &[f64],
        b: &[f64],
        c: &mut [f64],
        o: [usize; 3],
        e: [usize; 3],
    );
}
pub trait GemmJob {
    type Output;
    fn run<K: TileKernel + Copy>(self, kernel: K) -> Self::Output;
}
#[derive(Clone, Copy)]
pub struct PreparedV3(pulp::x86::V3);
impl PreparedV3 {
    pub fn prepare() -> Option<Self> {
        pulp::x86::V3::try_new().map(Self)
    }
    #[inline(always)]
    pub fn execute<J: GemmJob>(self, job: J) -> J::Output {
        struct Wrap<J>(J);
        impl<J: GemmJob> WithSimd for Wrap<J> {
            type Output = J::Output;
            #[inline(always)]
            fn with_simd<S: Simd>(self, s: S) -> Self::Output {
                assert_eq!(size_of::<S::f64s>(), 4 * size_of::<f64>());
                self.0.run(V3Kernel(s))
            }
        }
        let op = Wrap(job);
        // Actual job carries plan, input/output slices and paid meter ref.
        // This deliberately bypasses Pulp's short-closure union fastcall.
        assert!(size_of_val(&op) > 8 * size_of::<usize>());
        Arch::V3(self.0).dispatch(op)
    }
}
#[derive(Clone, Copy)]
pub struct ScalarFma;
impl TileKernel for ScalarFma {
    #[inline(always)]
    fn tile(self, p: TilePlan, a: &[f64], b: &[f64], c: &mut [f64], o: [usize; 3], e: [usize; 3]) {
        scalar_tile(p, a, b, c, o, e)
    }
    #[inline(always)]
    fn short<const NK: usize, const NJ: usize>(
        self,
        p: TilePlan,
        a: &[f64],
        b: &[f64],
        c: &mut [f64],
        o: [usize; 3],
        e: [usize; 3],
    ) {
        scalar_tile(p, a, b, c, o, e)
    }
}
#[derive(Clone, Copy)]
struct V3Kernel<S: Simd>(S);
impl<S: Simd> TileKernel for V3Kernel<S> {
    #[inline(always)]
    fn tile(self, p: TilePlan, a: &[f64], b: &[f64], c: &mut [f64], o: [usize; 3], e: [usize; 3]) {
        tile(self.0, p, a, b, c, o, e)
    }
    #[inline(always)]
    fn short<const NK: usize, const NJ: usize>(
        self,
        p: TilePlan,
        a: &[f64],
        b: &[f64],
        c: &mut [f64],
        o: [usize; 3],
        e: [usize; 3],
    ) {
        short_tile::<S, NK, NJ>(self.0, p, a, b, c, o, e)
    }
}
#[inline(always)]
fn scalar_tile(
    p: TilePlan,
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
    [i0, j0, k0]: [usize; 3],
    [ni, nj, nk]: [usize; 3],
) {
    for j in j0..j0 + nj {
        for k in k0..k0 + nk {
            let bk = b[j * p.k + k];
            let aa = &a[k * p.m + i0..k * p.m + i0 + ni];
            let cc = &mut c[j * p.m + i0..j * p.m + i0 + ni];
            for (x, y) in aa.iter().zip(cc) {
                *y = x.mul_add(bk, *y);
            }
        }
    }
}

// Specialized small-inner path: retain 16 rows at once and up to two
// output columns. NK/NJ/V are compile-time bounded. Each result keeps
// one ascending-k fused update for every existing paid product term.
// Full SIMD groups only, no masked/partial load/store or allocation.
#[inline(always)]
fn short_vectors<S: Simd, const NK: usize, const NJ: usize, const V: usize>(
    s: S,
    p: TilePlan,
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
    row: usize,
    j0: usize,
    k0: usize,
) {
    let zero = s.splat_f64s(0.0);
    let mut acc = [[zero; V]; NJ];
    for j in 0..NJ {
        let begin = (j0 + j) * p.m + row;
        let (head, tail) = S::as_simd_f64s(&c[begin..begin + 4 * V]);
        debug_assert!(tail.is_empty() && head.len() == V);
        acc[j].copy_from_slice(head);
    }
    for k in 0..NK {
        let begin = (k0 + k) * p.m + row;
        let (head, tail) = S::as_simd_f64s(&a[begin..begin + 4 * V]);
        debug_assert!(tail.is_empty() && head.len() == V);
        for j in 0..NJ {
            let bk = s.splat_f64s(b[(j0 + j) * p.k + k0 + k]);
            for v in 0..V {
                acc[j][v] = s.mul_add_f64s(head[v], bk, acc[j][v]);
            }
        }
    }
    for j in 0..NJ {
        let begin = (j0 + j) * p.m + row;
        let (head, tail) = S::as_mut_simd_f64s(&mut c[begin..begin + 4 * V]);
        debug_assert!(tail.is_empty() && head.len() == V);
        head.copy_from_slice(&acc[j]);
    }
}

#[inline(always)]
fn short_tile<S: Simd, const NK: usize, const NJ: usize>(
    s: S,
    p: TilePlan,
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
    [i0, j0, k0]: [usize; 3],
    [ni, nj, nk]: [usize; 3],
) {
    debug_assert!(NK == nk && NJ == nj && k0 == 0 && j0 == 0 && ni <= 16);
    // No reads of A/B/C before rectangle authorization. A full 16-row
    // block is exactly four safe vectors, up to eight accumulator
    // vectors/256 logical numeric bytes, matching current bound.
    let mut i = i0;
    let end = i0 + ni;
    if end - i >= 16 {
        short_vectors::<S, NK, NJ, 4>(s, p, a, b, c, i, j0, k0);
        i += 16;
    }
    if end - i >= 8 {
        short_vectors::<S, NK, NJ, 2>(s, p, a, b, c, i, j0, k0);
        i += 8;
    }
    if end - i >= 4 {
        short_vectors::<S, NK, NJ, 1>(s, p, a, b, c, i, j0, k0);
        i += 4;
    }
    if i < end {
        scalar_tile(p, a, b, c, [i, j0, k0], [end - i, nj, nk]);
    }
}

#[inline(always)]
fn tile<S: Simd>(
    s: S,
    p: TilePlan,
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
    [i0, j0, k0]: [usize; 3],
    [ni, nj, nk]: [usize; 3],
) {
    // Full safe lanes only; 2 vectors by up to 4 columns = 256 bytes
    // numeric stack bound. No inactive-column FMA, no masked ASM,
    // no heap allocation, no ownership copy.
    let mut i = i0;
    let i_end = i0 + ni;
    while i_end - i >= 8 {
        let z = s.splat_f64s(0.0);
        let mut acc = [[z; 2]; 4];
        for j in 0..nj {
            let begin = (j0 + j) * p.m + i;
            let (v, t) = S::as_simd_f64s(&c[begin..begin + 8]);
            debug_assert!(t.is_empty() && v.len() == 2);
            acc[j] = [v[0], v[1]];
        }
        for k in k0..k0 + nk {
            let begin = k * p.m + i;
            let (v, t) = S::as_simd_f64s(&a[begin..begin + 8]);
            debug_assert!(t.is_empty() && v.len() == 2);
            for j in 0..nj {
                let bk = s.splat_f64s(b[(j0 + j) * p.k + k]);
                acc[j][0] = s.mul_add_f64s(v[0], bk, acc[j][0]);
                acc[j][1] = s.mul_add_f64s(v[1], bk, acc[j][1]);
            }
        }
        for j in 0..nj {
            let begin = (j0 + j) * p.m + i;
            let (v, t) = S::as_mut_simd_f64s(&mut c[begin..begin + 8]);
            debug_assert!(t.is_empty() && v.len() == 2);
            v[0] = acc[j][0];
            v[1] = acc[j][1];
        }
        i += 8;
    }
    if i_end - i >= 4 {
        let z = s.splat_f64s(0.0);
        let mut acc = [z; 4];
        for j in 0..nj {
            let begin = (j0 + j) * p.m + i;
            let (v, t) = S::as_simd_f64s(&c[begin..begin + 4]);
            debug_assert!(t.is_empty() && v.len() == 1);
            acc[j] = v[0];
        }
        for k in k0..k0 + nk {
            let begin = k * p.m + i;
            let (v, t) = S::as_simd_f64s(&a[begin..begin + 4]);
            debug_assert!(t.is_empty() && v.len() == 1);
            for j in 0..nj {
                let bk = s.splat_f64s(b[(j0 + j) * p.k + k]);
                acc[j] = s.mul_add_f64s(v[0], bk, acc[j]);
            }
        }
        for j in 0..nj {
            let begin = (j0 + j) * p.m + i;
            let (v, t) = S::as_mut_simd_f64s(&mut c[begin..begin + 4]);
            debug_assert!(t.is_empty() && v.len() == 1);
            v[0] = acc[j];
        }
        i += 4;
    }
    if i < i_end {
        scalar_tile(p, a, b, c, [i, j0, k0], [i_end - i, nj, nk]);
    }
}
