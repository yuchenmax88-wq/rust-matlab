//! Explicit profiled ordinary GEMM; no hidden fallback.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastGemmBackendV1 {
    ScalarFma,
    X86V3Fma,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemmExecutionProfileV2 {
    OrdinaryF64V1,
    OrdinaryFastFmaV1 { backend: FastGemmBackendV1 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActualGemmBackendV1 {
    OrdinaryNonfused,
    ScalarFma,
    X86V3Fma,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemmUnavailableReasonV1 {
    UnsupportedTarget,
    FeatureDisabled,
    CpuCapability,
}
impl FastGemmBackendV1 {
    pub fn label(self) -> &'static str {
        match self {
            Self::ScalarFma => "scalar-fma",
            Self::X86V3Fma => "x86-v3-fma",
        }
    }
}
impl GemmExecutionProfileV2 {
    pub fn label(self) -> &'static str {
        match self {
            Self::OrdinaryF64V1 => "ordinary-f64-v1",
            Self::OrdinaryFastFmaV1 { .. } => "ordinary-fast-fma-v1",
        }
    }
}
impl ActualGemmBackendV1 {
    pub fn label(self) -> &'static str {
        match self {
            Self::OrdinaryNonfused => "ordinary-nonfused",
            Self::ScalarFma => "scalar-fma",
            Self::X86V3Fma => "x86-v3-fma",
        }
    }
}
impl GemmUnavailableReasonV1 {
    pub fn label(self) -> &'static str {
        match self {
            Self::UnsupportedTarget => "unsupported-target",
            Self::FeatureDisabled => "feature-disabled",
            Self::CpuCapability => "cpu-capability",
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum PreparedGemm {
    Ordinary,
    #[cfg(all(
        feature = "native-gemm-pulp-experimental",
        target_arch = "x86_64",
        target_env = "gnu",
        target_abi = "",
        any(
            all(target_os = "linux", target_vendor = "unknown"),
            all(target_os = "windows", target_vendor = "pc")
        )
    ))]
    Scalar,
    #[cfg(all(
        feature = "native-gemm-pulp-experimental",
        target_arch = "x86_64",
        target_env = "gnu",
        target_abi = "",
        any(
            all(target_os = "linux", target_vendor = "unknown"),
            all(target_os = "windows", target_vendor = "pc")
        )
    ))]
    V3(ruat_gemm_pulp::PreparedV3),
}
impl PreparedGemm {
    pub(crate) fn prepare(
        requested: GemmExecutionProfileV2,
    ) -> Result<Self, GemmUnavailableReasonV1> {
        match requested {
            GemmExecutionProfileV2::OrdinaryF64V1 => Ok(Self::Ordinary),
            GemmExecutionProfileV2::OrdinaryFastFmaV1 { backend: _backend } => {
                if !cfg!(all(
                    target_arch = "x86_64",
                    target_env = "gnu",
                    target_abi = "",
                    any(
                        all(target_os = "linux", target_vendor = "unknown"),
                        all(target_os = "windows", target_vendor = "pc")
                    )
                )) {
                    return Err(GemmUnavailableReasonV1::UnsupportedTarget);
                }
                #[cfg(all(
                    feature = "native-gemm-pulp-experimental",
                    target_arch = "x86_64",
                    target_env = "gnu",
                    target_abi = "",
                    any(
                        all(target_os = "linux", target_vendor = "unknown"),
                        all(target_os = "windows", target_vendor = "pc")
                    )
                ))]
                {
                    match _backend {
                        FastGemmBackendV1::ScalarFma => Ok(Self::Scalar),
                        FastGemmBackendV1::X86V3Fma => ruat_gemm_pulp::PreparedV3::prepare()
                            .map(Self::V3)
                            .ok_or(GemmUnavailableReasonV1::CpuCapability),
                    }
                }
                #[cfg(not(all(
                    feature = "native-gemm-pulp-experimental",
                    target_arch = "x86_64",
                    target_env = "gnu",
                    target_abi = "",
                    any(
                        all(target_os = "linux", target_vendor = "unknown"),
                        all(target_os = "windows", target_vendor = "pc")
                    )
                )))]
                {
                    Err(GemmUnavailableReasonV1::FeatureDisabled)
                }
            }
        }
    }
    pub(crate) fn actual(self) -> ActualGemmBackendV1 {
        match self {
            Self::Ordinary => ActualGemmBackendV1::OrdinaryNonfused,
            #[cfg(all(
                feature = "native-gemm-pulp-experimental",
                target_arch = "x86_64",
                target_env = "gnu",
                target_abi = "",
                any(
                    all(target_os = "linux", target_vendor = "unknown"),
                    all(target_os = "windows", target_vendor = "pc")
                )
            ))]
            Self::Scalar => ActualGemmBackendV1::ScalarFma,
            #[cfg(all(
                feature = "native-gemm-pulp-experimental",
                target_arch = "x86_64",
                target_env = "gnu",
                target_abi = "",
                any(
                    all(target_os = "linux", target_vendor = "unknown"),
                    all(target_os = "windows", target_vendor = "pc")
                )
            ))]
            Self::V3(_) => ActualGemmBackendV1::X86V3Fma,
        }
    }
    pub(crate) fn multiply<M: Monitor>(
        self,
        p: GemmCorePlanV1,
        a: &[f64],
        b: &[f64],
        out: &mut [f64],
        meter: &mut M,
    ) -> Result<(), Error<M::Error>> {
        if a.len() != p.a || b.len() != p.b || out.len() != p.c {
            return Err(Error::Kernel(GemmCoreRejectV1::Length));
        }
        match self {
            Self::Ordinary => multiply_into(p, a, b, out, meter),
            #[cfg(all(
                feature = "native-gemm-pulp-experimental",
                target_arch = "x86_64",
                target_env = "gnu",
                target_abi = "",
                any(
                    all(target_os = "linux", target_vendor = "unknown"),
                    all(target_os = "windows", target_vendor = "pc")
                )
            ))]
            Self::Scalar => {
                use ruat_gemm_pulp::GemmJob;
                Operation {
                    p,
                    a,
                    b,
                    out,
                    meter,
                }
                .run(ruat_gemm_pulp::ScalarFma)
            }
            #[cfg(all(
                feature = "native-gemm-pulp-experimental",
                target_arch = "x86_64",
                target_env = "gnu",
                target_abi = "",
                any(
                    all(target_os = "linux", target_vendor = "unknown"),
                    all(target_os = "windows", target_vendor = "pc")
                )
            ))]
            Self::V3(v) => v.execute(Operation {
                p,
                a,
                b,
                out,
                meter,
            }),
        }
    }
}
#[cfg(all(
    feature = "native-gemm-pulp-experimental",
    target_arch = "x86_64",
    target_env = "gnu",
    target_abi = "",
    any(
        all(target_os = "linux", target_vendor = "unknown"),
        all(target_os = "windows", target_vendor = "pc")
    )
))]
use ruat_gemm_pulp::{GemmJob, TileKernel, TilePlan};
#[cfg(all(
    feature = "native-gemm-pulp-experimental",
    target_arch = "x86_64",
    target_env = "gnu",
    target_abi = "",
    any(
        all(target_os = "linux", target_vendor = "unknown"),
        all(target_os = "windows", target_vendor = "pc")
    )
))]
struct Operation<'a, M> {
    p: GemmCorePlanV1,
    a: &'a [f64],
    b: &'a [f64],
    out: &'a mut [f64],
    meter: &'a mut M,
}
#[cfg(all(
    feature = "native-gemm-pulp-experimental",
    target_arch = "x86_64",
    target_env = "gnu",
    target_abi = "",
    any(
        all(target_os = "linux", target_vendor = "unknown"),
        all(target_os = "windows", target_vendor = "pc")
    )
))]
impl<M: Monitor> GemmJob for Operation<'_, M> {
    type Output = Result<(), Error<M::Error>>;
    #[inline(always)]
    fn run<K: TileKernel + Copy>(self, kernel: K) -> Self::Output {
        macro_rules! short {
            ($k:literal,$n:literal) => {
                self.rectangles(|p, a, b, c, o, e| kernel.short::<$k, $n>(p, a, b, c, o, e))
            };
        }
        match (self.p.k, self.p.n) {
            (1, 1) => short!(1, 1),
            (2, 1) => short!(2, 1),
            (3, 1) => short!(3, 1),
            (4, 1) => short!(4, 1),
            (1, 2) => short!(1, 2),
            (2, 2) => short!(2, 2),
            (3, 2) => short!(3, 2),
            (4, 2) => short!(4, 2),
            _ => self.rectangles(|p, a, b, c, o, e| kernel.tile(p, a, b, c, o, e)),
        }
    }
}
#[cfg(all(
    feature = "native-gemm-pulp-experimental",
    target_arch = "x86_64",
    target_env = "gnu",
    target_abi = "",
    any(
        all(target_os = "linux", target_vendor = "unknown"),
        all(target_os = "windows", target_vendor = "pc")
    )
))]
impl<M: Monitor> Operation<'_, M> {
    #[inline(always)]
    fn rectangles(
        self,
        mut tile: impl FnMut(TilePlan, &[f64], &[f64], &mut [f64], [usize; 3], [usize; 3]),
    ) -> Result<(), Error<M::Error>> {
        let Self {
            p,
            a,
            b,
            out,
            meter,
        } = self;
        let tp = TilePlan {
            m: p.m,
            k: p.k,
            n: p.n,
        };
        for jj in (0..p.n).step_by(TJ) {
            let j_end = jj + (p.n - jj).min(TJ);
            for ii in (0..p.m).step_by(TI) {
                let i_end = ii + (p.m - ii).min(TI);
                for kk in (0..p.k).step_by(TK) {
                    let nk = (p.k - kk).min(TK);
                    for j0 in (jj..j_end).step_by(4) {
                        let nj = (j_end - j0).min(4);
                        for i0 in (ii..i_end).step_by(16) {
                            let ni = (i_end - i0).min(16);
                            let span = GemmCoreSpanV1 {
                                phase: GemmCorePhaseV1::Multiply,
                                offset: j0 * p.m + i0,
                                elements: ni * nj * nk,
                                row: Some(i0),
                                col: Some(j0),
                                inner: Some(kk),
                                row_count: Some(ni),
                                col_count: Some(nj),
                                inner_count: Some(nk),
                            };
                            meter.before(span).map_err(Error::Meter)?;
                            tile(tp, a, b, out, [i0, j0, kk], [ni, nj, nk]);
                            meter.after(span);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
// Logical conservative stack role; actual stack/peak separately observed.
pub(crate) const FAST_GEMM_STACK_ROLE_BYTES_V2: usize = 512;
