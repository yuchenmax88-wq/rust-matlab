# Ordinary scalable native planar radix-2 FFT/IFFT (N7e2)

**Current development source, not a formal v1.0 release.**

The fresh primary native typed calculation route executes FFT/IFFT directly on
canonical finite real64 or two-plane complex128 vectors. Supported shapes
are [N], [1,N] and [N,1]; every supported shape is preserved. N=0 returns
two genuine empty owners; N=1 preserves real/imaginary word bits. For N>1,
N must be a power of two. Larger vectors are admitted by checked physical
capacity, work and metadata budgets, not the old certified FFT's 1024-point limit.

The existing complex value and the same atomic group transaction are reused.
The ordinary radix-2 kernel writes directly into two final tracked output
planes. No interleaved conversion, numerical staging array or scratch
allocation is added. Forward sign is negative, inverse positive with
normalization by N at the end. Actual output is finite or typed refusal.
An unnormalized inverse intermediate can overflow even if a mathematical
final value is representable; no hidden scaling/retry or false success is
claimed. Ordinary libm results obey external numerical tolerances, not
cross-platform bit-identical transcendental results. The legacy certified
fixed-length path remains separate, not a fallback.

## Example

```sh
cargo build --release --locked --offline --bin ruat
printf 'A=[1 2];Y=fft(A);\n' > fft.rscript
target/release/ruat calc fft.rscript --result Y
```

For large inputs use canonical NVARRAY1 or NVCOMPL1 and the native binary
output carrier, not inline JSON. A small example is included in
[NVCOMPL1 ingress](NV-NATIVE-CALC-COMPLEX-INGRESS.md). A real/imaginary
projection uses the actual underlying output plane, not a new numeric copy.

## Scope and next steps

This is the first scalable ordinary vector FFT path; arbitrary lengths,
axis/batch transforms and audited optional accelerated backends are future
work. An external library must have its exact license, offline supply chain,
memory/scratch and cancellation behavior audited before adoption. No
MATLAB speed/compatibility claim follows from a cloud numerical validation.

## Independent evidence

Independent optimized executable SHA256
`e4acaab138e520217b1e4506d92d7170ab70547752287abace438a9e6add60ea`,
9,596,800 bytes. V182/182 and SciPy12/12 pass. The independent numerical
oracle uses 90-decimal direct DFT for small vectors and all-frequency
analytic reference for fully populated 65,536 and 131,072 point vectors.

| Actual peak size | 131,072 point forward | 131,072 point inverse | Same-script roundtrip |
|---|---:|---:|---:|
| Butterflies per transform | 1,114,112 | 1,114,112 | two transforms |
| Twiddles per transform | 131,071 | 131,071 | two transforms |
| Numerical ledger resident peak (B) | 4,194,304 | 4,194,304 | 6,291,456 |
| Maximum absolute complex error | 1.2947314e-15 | 9.2098098e-21 | 1.1102230e-16 |
| Relative L2 error | 1.3618430e-18 | 1.1363500e-18 | 6.8722321e-19 |

External NumPy 2.3.5 / SciPy 1.17.0 with Python 3.12.16:
12 genuine native carrier FFT/IFFT/roundtrip operations and 884,736 scalar output components
evaluated against all-bin external reference, including binary exponents
-300..300. Maximum normalized relative L2 error 6.4311643e-16; maximum
Parseval relative error 5.4489523e-16. These are the actual specified
workloads, not a universal error or speed bound.

The logical ledger work tariff is exact for each operation, rather than
wall clock: with L=log2(N) (zero for N=0), B=NL/2, T=max(N-1,0),
Q=N only for inverse N>1, W=(C64?5:4)N+4T+22B+8Q+2N.
The two output planes are atomically committed. Cancellation, work and
allocation failures retain the paid prefix, not an invented successful
receipt. See [frozen numerical oracle](../validation/native-fft-calc-v/README.md),
[external oracle](../validation/native-fft-calc-v/external-scipy/README.md),
and [resource preregistration](../validation/native-fft-calc-r/PREREG.md).

Actual 21 focused resource/authority checks pass in Debug, O3 and the
direct optimized one-MiB stack harness. Full default 2,111 and expanded
2,147 passed with zero failures, 88 explicitly ignored in each. Three
strict Clippy configurations and 49 independent acceptance checks passed.
The four offline artifacts built twice byte-identically. The preceding
N7e1 revision passed all 38 Windows/Linux remote CI jobs; this revision's
remote CI is to be verified after publication.

## 简体中文

当前主计算引擎支持原生 F64 或双平面复数的普通 FFT/IFFT：向量
[N]、[1,N]、[N,1]，0 点和 1 点有真实的两平面输出，其他点数
须为 2 的幂。不再沿用旧版认证 FFT 1024 点的固定上限，
按硬件可提供的资源预算和实际可表示范围准入。原生二进制输入输出
避免大数组 JSON 开销；直接在最终两个实际结果平面执行，不额外
创建交错数组或临时数值缓存。逆变换末尾除 N，如实际中间值溢出，
明确拒绝、无隐藏重试，不伪造结果。

65,536 与 131,072 点真实向量完成全频点独立高精度对照；
131,072 点单变换数值账本峰值 4 MiB，双变换往返 6 MiB，
实测往返最大绝对误差 1.11e-16（上述合成基准）。
独立 182/182 CLI 和 SciPy 12/12 通过；后者比较 884,736
个真实输出分量。未进行同机 MATLAB 性能比较，不声称跑赢 MATLAB。
下一步是任意长度、按轴批处理与审计合格的加速后端。
