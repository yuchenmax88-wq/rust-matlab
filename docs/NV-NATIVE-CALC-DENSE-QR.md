# Reusable column-pivoted QR least squares in the primary typed engine (N7d1)

N7d1 connects the existing A04 ordinary column-pivoted Householder QR
numeric core directly to the primary Rust calculation engine. It is not
a second QR solver. The native flow holds one immutable factor, and each
full-column-rank solve returns a genuine two-component result: the
solution and the transformed residual norm for each RHS column.

The factor stores three actual resource-owned buffers: packed matrix
(m×n), reflector coefficients (n), and permutation (n). Each solve has
one temporary m-word work vector and two real output owners (n×p and
1×p). The scratch is destroyed and its reservation released before both
outputs are prepared and committed atomically. A refusal or cancellation
does not expose a partially committed pair. Each projection is a borrowed
view of the existing component; neither repeats the solve nor creates a
numeric owner.

## One solve, two genuine outputs

This synthetic exact least-squares example has
A rows [1,0], [1,1], [1,2], [1,3] and two independent RHS columns.
The exact coefficient columns are [3,2], [-1,0.5]. The residual vectors
are respectively [1,-2,1,0] and [0,1,-2,1], orthogonal to both A columns.
Each residual norm is sqrt(6); the ordinary binary64 implementation is
checked using the frozen independent oracle, not by requiring a fictitious
exact symbolic result.

```python
from pathlib import Path
import struct

def dense(name, rows, cols, values):
    assert len(values) == rows * cols
    Path(name).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<'+'d'*len(values), *values))

dense('A.nvdense', 4, 2, [1,1,1,1,0,1,2,3])
dense('B.nvdense', 4, 2, [4,3,8,9,-1,.5,-2,1.5])
Path('example.rscript').write_text(
    'F=dense_qr(A); G=F; P=dense_qr_solve(A,G,B); Q=P;'
    'X=qr_solution(P); R=qr_residual(Q); out=X+R;')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The fresh calculation can select X or R individually instead of out.
The 1×p residual row broadcasts across the n×p solution in the example.
The result receipt distinguishes actual factor/solve operations from
actual solution/residual projection calls.

## Numerical and resource scope

- Ordinary finite canonical F64 rank-2 matrices, m>=n>0, p>0.
  The existing rank and numerical thresholds remain authoritative.
  Rank-deficient systems, underdetermined systems and certified residual
  calculation are not implemented by this path.
- Source and factor share genuine original owner identity; an equal-byte
  but distinct input is not interchangeable. Aliases do not repeat work.
- Narrow legacy u32 count ABI and native checked u64 counts share the
  same numeric implementation. Explicit work tariff and actual counts,
  capacities and owner identities are separate.
- Opaque factor and result pair cannot be serialized or selected as raw
  numeric arrays. Mixed factor families, other noncanonical inputs,
  structured/persistent scope and unsupported backends explicitly refuse.
- This does not execute MATLAB scripts and does not claim MATLAB
  performance parity. The independent oracle checks original
  least-squares stationarity and residual values.

[Independent verification](../validation/native-dense-qr-calc-v/README.md)

```sh
python -B validation/native-dense-qr-calc-v/score.py target/release/ruat target/dense-qr-proof-new --scale
```

## 简体中文

现有 A04 列主元 Householder QR 算法接入主计算引擎，不再另造求解器。
面向有限 F64、满列秩的超定方程。分解一次后可复用真实不可变因子；
每次求解同时生成系数矩阵 X 与各右端列变换后残差范数 R，两个真实
数值所有者原子提交。临时向量先实际销毁再释放账本保留项；实测取消
或拒绝不能发布半个结果。投影视图及别名不重复求解，不新建数值所有者。
普通浮点结果与独立原方程残差、正交性参考对照，不称为精确残差认证。
不支持欠定/秩亏、混合分解族、持久/结构化作用域或完整 MATLAB 语义。

## Actual numerical evidence (2027-01-02)

The independent actual optimized CLI scorer passed **66/66** cases:
32 successful computations and 34 explicit expected refusals. The real
tall test uses every entry nonzero in a 100,000×3 matrix, with independent
orthogonal Hadamard-pattern columns and two different 100,000×2 RHS
matrices. Each of the four selection runs factors once, solves twice,
and projects both components for both results. The original least-squares
stationarity and residual norms are independently checked against exact
rational constructions, and every emitted binary64 word is checked.

| Actual selected result | Whole CLI elapsed, cloud Linux | Logical numerical peak | Actual paid work |
|---|---:|---:|---:|
| First solution X | 0.041645 s | 8,800,176 B | 48,736,225 |
| First residual R | 0.040917 s | 8,800,176 B | 48,736,213 |
| Second solution Y | 0.040573 s | 8,800,176 B | 48,736,225 |
| Second residual S | 0.043533 s | 8,800,176 B | 48,736,213 |

Each run has 12 actual accepted allocations, one actual factor and two
actual solves; factor storage is [2,400,000, 24, 24] B, each solve
temporarily allocates 800,000 B and commits [48, 16] B outputs. Actual
factor work is 27,017,044 and each solve work is 9,809,580; true operation
poll counts are 14,483/7,850, respectively. Factor permutation [2,1,0],
original residual squared norm pairs [6250,56250] and [25000,156250].
All four observed output SHA256 checks passed; see the actual raw
receipts and independent fixture. This memory peak is the numerical
ledger, not measured process RSS. The timings include process and file
I/O; they are not same-machine MATLAB timings or an arbitrary-workload
performance claim.

[Actual scores](../validation/native-dense-qr-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [X](../validation/native-dense-qr-calc-v/actual/true_tall_100000_X/stdout.json)
· [R](../validation/native-dense-qr-calc-v/actual/true_tall_100000_R/stdout.json)
· [Y](../validation/native-dense-qr-calc-v/actual/true_tall_100000_Y/stdout.json)
· [S](../validation/native-dense-qr-calc-v/actual/true_tall_100000_S/stdout.json).

66/66真实CLI通过（32实际计算，34预期明确拒绝）。10万×3全量非零真实
合成矩阵、两组独立10万×2右端，分别选择两组解及两组残差，共四次实际
运行。每次真实一次分解、两次求解、12次分配；全部输出位及原始最小二乘
残差/正交性对照通过。整次优化云Linux CLI约0.0406–0.0435秒，数值
账本峰值8,800,176 B。不是进程RSS，不是MATLAB同机对拍，也不代表任意
规模的性能承诺。

Fixture-only independent test corrections: original frozen SHA list is
preserved. The existing language keyword `repeat` was inadvertently used
as a binding; rename to `repeat_out` changes no expected numeric values or
operation/resource assertions. The R controls use two distinct real
one-word owners rather than duplicate same-job pins, and a zero disk quota
for inline scope checks with only the actual used input. All original
typed refusal and cleanup assertions are retained.


Final exact-source cloud Linux validation: **1,975 default / 2,011
all-feature tests passed**, zero failures, 88 explicitly ignored. New
20 focused independent checks passed in standard Debug, optimized O3
and direct optimized 1 MiB stacks. All 49 independent acceptance
checks and three strict Clippy configurations passed. Prior 192
primary actual CLI cases and their archived inputs/outputs/receipts
were byte-identical (elapsed timings excluded); old schema9/8/7
84/92/29 raw files and 173 historic cases matched, 12 earlier
actual scale tests and three additional 400,000-observation R
streams passed, and real WASM schema8 projection checks passed 45/45.
Canonical optimized executable 9,351,344 bytes, below the current
9 MiB budget. Offline workbench and viewer build twice byte-identical.
The expanded gate includes all features, including the separately
gated typed MAT5 code; its two lint-only full-chunk iterator changes
do not change the finite test or default numerical paths.

The previous exact N7c1 GitHub standard CI passed 8/8 and opt-in 30/30
on Windows/Linux. N7d1 dedicated actual scale checks are in the
cross-platform workflow; the new remote result is separate from
the completed local cloud gate.

[Actual gate report](../validation/native-dense-qr-calc-v/actual/ACTUAL-GATES.json).
