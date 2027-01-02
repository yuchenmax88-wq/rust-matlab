# Explicit rank-aware CPQR basic least squares (N7d2)

The primary typed engine accepts an explicit rank-truncation policy
through `dense_qr_ranked(A)`. It shares the existing ordinary
column-pivoted Householder QR numeric core and the actual resource-owned
three-buffer factor and atomic two-output solve. It does not silently
weaken the existing strict full-column-rank `dense_qr(A)`.

At the first actual CPQR pivot norm at or below the existing numerical
threshold, the ranked path stops before that pivot is accepted. It
solves on the actually selected column subspace and fills inactive
original coefficients with canonical positive zero. The resulting
numerical rank is a CPQR threshold decision, not an exact rank or
condition certificate. For exact column dependence it is a basic
least-squares solution; it is not the minimum-norm or pseudoinverse
solution. For threshold-truncated columns the residual/stationarity
guarantee applies only to the selected column subspace.

## Exact duplicate-column example

```python
from pathlib import Path
import struct

def dense(name, rows, cols, values):
    assert len(values) == rows*cols
    Path(name).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<'+'d'*len(values), *values))

# Both columns equal [1,2,3]; B equals that column.
dense('A.nvdense', 3, 2, [1,2,3,1,2,3])
dense('B.nvdense', 3, 1, [1,2,3])
Path('example.rscript').write_text(
    'F=dense_qr_ranked(A); P=dense_qr_solve(A,F,B);'
    'X=qr_solution(P); R=qr_residual(P);')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --result X \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

Mathematically the selected first-column basic solution is [1,0],
whereas the minimum-norm solution is [0.5,0.5]. The ordinary binary64
actual result is checked against the independently frozen numeric
oracle, not asserted to be exact symbolic arithmetic. The actual
ranked factor receipt exposes numerical rank and reason. Select R
to obtain per-RHS transformed residual norms from the genuine pair.

## Boundaries

- Ordinary finite canonical F64 rank-2 m>=n>0 with B m×p.
- Explicit ranked fresh straight-line program only; no hidden fallback.
- Factor source and rank stamp are authenticated. Real factor storage,
  measured arithmetic counts, actual completed rank and padding prefix,
  conservative paid quote, and actual two result owners are distinct.
- Signed zero and all-zero sources have a genuine source hash; a zero
  source uses working scale +1, original maximum +0, rank0, with no
  inactive reflector/backsolve/scatter. RHS norm is returned, X all +0.
- No unconstrained rank-deficient minimum norm, underdetermined matrix,
  SVD, external script execution, or MATLAB performance claim.

[Independent validation](../validation/native-dense-qr-ranked-calc-v/README.md)

## 简体中文

主计算引擎新增显式秩感知CPQR，沿用已有列主元Householder QR数值内核
及分解三缓冲/解与残差两个真实所有者的原子提交。按现有数值阈值在首次
不合格主元停止，基于已选列求基本最小二乘解，未选系数填正零。精确相关
列时得到原方程基本解，阈值截断时仅保证已选子空间的最小二乘关系。
不声称精确秩证明、最小范数或伪逆，也不将其当成SVD。原有严格满列秩
模式独立保留，不自动降级，真实身份/费用/取消及原子性保持验证。

## Actual numerical evidence (2027-01-02)

The independent actual optimized CLI scorer passed **54/54** cases:
34 computed and 20 expected typed refusals. The real 100,000×3
rank-two test uses full nonzero storage, with columns u, 2v, and 4u
for exact mutually orthogonal vectors u and v. Its actual selected
permutation [2,1,0] and numerical rank2 are independently checked.
Two independent 100,000×2 RHS matrices are solved in every invocation;
the four result selections check every output word, canonical inactive
+0, original residual squared pairs [6250,56250] and [25000,156250],
and selected-column stationarity.

| Actual selected result | Whole CLI elapsed, cloud Linux | Logical numerical peak | Actual paid work |
|---|---:|---:|---:|
| First solution X | 0.040723 s | 8,800,176 B | 48,736,438 |
| First residual R | 0.041606 s | 8,800,176 B | 48,736,426 |
| Second solution Y | 0.041506 s | 8,800,176 B | 48,736,438 |
| Second residual S | 0.042953 s | 8,800,176 B | 48,736,426 |

Each run has 12 actual accepted allocations, one factorization and
two real solves. Factor owners are [2,400,000,24,24] B. Each solve
uses actual scratch800,000 B and commits 48B solution + 16B residual.
The factor pads exactly one inactive tau word. Actual reserved factor
work is 27,017,153 and each solve 9,809,632, with actual completed
poll counts 13,701 and 6,280 respectively; conservative quotes
are reported separately from actual counters. The independently
frozen stopping norm bit pattern is `3dd32ce493401318`,
factor digest `636abbf1081214b2b56923e6c0153c41f306e5ea244b4d46482a1da693d5e470`.
Logical numerical ledger peak is not process RSS. These timings
include whole CLI/file input/output and are neither a comparison
against MATLAB nor a claim about arbitrary matrices.

[Actual scores](../validation/native-dense-qr-ranked-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [X](../validation/native-dense-qr-ranked-calc-v/actual/true_rank2_tall_X/stdout.json)
· [R](../validation/native-dense-qr-ranked-calc-v/actual/true_rank2_tall_R/stdout.json)
· [Y](../validation/native-dense-qr-ranked-calc-v/actual/true_rank2_tall_Y/stdout.json)
· [S](../validation/native-dense-qr-ranked-calc-v/actual/true_rank2_tall_S/stdout.json).

54/54真实CLI通过（34实际计算、20预期明确拒绝）。实际10万×3全量非零
秩2相关矩阵、两组独立10万×2右端，四次选择，每次同一真实分解复用两次
求解；选中列残差及独立数学正交性全部核对，未选系数规范正零。全部
输出原始位、因子哈希、真实工作和容量相符。整次优化云Linux约
0.0407–0.0430秒，数值账本峰值8,800,176B。不是进程RSS或MATLAB同机
对拍，不代表任意矩阵性能，更不代表最小范数的实现。


Final exact-source cloud Linux validation: **1,993 default / 2,029
all-feature tests passed**, zero failures, 88 explicitly ignored.
18 focused independent checks passed standard Debug, optimized O3
and direct optimized 1 MiB stacks. All 49 independent acceptance
checks and three strict Clippy configurations passed. All 258 prior
primary actual CLI cases, including all 66 earlier strict QR cases
and their archived receipts/inputs/outputs, were byte-identical
(elapsed timings excluded). Old schema9/8/7 84/92/29 raw files,
173 historical cases, 12 actual previous scale checks and three
additional actual 400,000-observation streams passed. Actual
WASM schema8 projection checks 45/45 passed, offline workbench
and viewer artifacts rebuilt byte-identically. Canonical optimized
executable 9,406,648 B below the current 9 MiB budget. The previous
exact N7d1 remote Linux/Windows standard 8/8 and opt-in 30/30
passed. N7d2 adds independent cross-platform CI; new remote results
are separate from the completed local gate.

[Actual gate report](../validation/native-dense-qr-ranked-calc-v/actual/ACTUAL-GATES.json).


Remote GitHub verification of exact N7d2 `b1f8b351`: [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53279188408) 8/8 and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53279188445) 30/30 succeeded across Windows/Linux (2027-01-02).
