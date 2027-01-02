# Reusable dense SPD Cholesky in the primary typed calculation engine (N7c1)

The native primary Rust calculation engine can factor a canonical dense
finite symmetric positive-definite matrix once, retain an opaque immutable
factor and solve multiple independent column-major RHS matrices. The
existing ordinary A04 lower-packed Cholesky numerical algorithm is shared
at the real allocation seam; the legacy typed interface and the primary
job-owned interface use the same checked arithmetic source. Actual wide
u64 operation counts in the native path and the original u32 legacy count
layout use one generic counter lane. Checked constant-time quote
calculation eliminates the previous per-row pricing loop without changing
the mathematical tariffs.

A native factor has one actual ledger-owned lower-packed F64 buffer,
with n(n+1)/2 words, and each solve commits one actual F64 n×p result.
The original source must remain authenticated. A matching alias of the
same source works; a different file with the same bytes cannot stand in
for the original. Factor aliases retain the same owner, never repeat
factorization.

## Factor once and solve two RHS matrices

This synthetic exact dyadic example uses a genuinely nonzero off-diagonal
SPD matrix. NVDENSE1 stores eight-byte magic, two little-endian u64
dimensions and column-major binary64 values.

```python
from pathlib import Path
import struct

def dense(name, rows, cols, values):
    assert len(values) == rows*cols
    Path(name).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<'+'d'*len(values), *values))

dense('A.nvdense', 2, 2, [4,2,2,2])
dense('B.nvdense', 2, 2, [6,4,0,2])
dense('C.nvdense', 2, 2, [8,4,6,2])
Path('example.rscript').write_text(
    'F=dense_chol(A); G=F; A2=A;'
    'X=dense_chol_solve(A2,G,B); Y=dense_chol_solve(A,F,C); out=X+Y;')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --native-input C=C.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The exact column-major solutions are X=[1,1,-1,2] and Y=[2,0,2,-1],
giving out=[3,1,1,1]. One actual factorization, two actual solves.

## Numerical and resource scope

- Requires ordinary finite F64, positive square dimensions and existing
  actual symmetry/positive-pivot/near-threshold checks. An ordinary
  numerical factor is not an exact SPD certificate.
- Authenticated source, factor and RHS are real tracked owners. Lower
  conservative work tariff is prepaid once; actual progress, capacities
  and counts are separate. No factor/result copy into an untracked wrapper.
- Cancelled or refused operations preserve actual paid prefix/diagnostic.
  Actual holders are destroyed before provisional reservations are
  released; no partial output file is published.
- Fresh ordinary straight-line primary programs only. Mixed other factor
  families, CSC, structured or persistent factor scope, and opaque
  factor selection/serialization explicitly refuse rather than fallback.
- The actual completion receipts carry digest, owner IDs, capacity, booked
  tariff and wide counts. No condition estimate or certified residual claim.
  Independent numerical oracle checks actual outputs and original residual.

[Independent verification procedure](../validation/native-dense-chol-calc-v/README.md).

```sh
python -B validation/native-dense-chol-calc-v/score.py target/release/ruat target/dense-chol-proof-new --scale
```

## 简体中文

普通有限 F64 正定稠密矩阵 Cholesky 分解接入同一个主计算引擎。使用已有
A04 真实数值算法及下三角压缩存储，分解一次后复用同一个真实不可变所有者，
不复制因子或退回旧静态限额接口。分解必须对应实际原始矩阵所有者，别名共享身份，
不同文件即便字节相同也不能冒充源。旧 u32 计数 ABI 与新 u64 实际宽计数共用
一个泛型检查数值路径，原有数值阈值不变；报价从实际数学公式常量时间计算，
工作量显式预付，实际数值计数与容量另行列出。真实取消严格先毁掉实际缓存再
释放账本保留项，不退还已预付工作、不产生伪造的成功结果。
当前只开放普通新启动主 calc 的固定范围，不表示完整 MATLAB 兼容或正定认证。

## Actual numerical evidence (2027-01-02)

The independent actual CLI scorer passed **50/50** cases (18 successful,
32 explicit typed refusals). Both large cases are genuine full-storage
dense SPD matrices with every entry nonzero, derived from a known
nonsingular lower triangular L. Each actual calculation performs one
factorization, two independently varied n×2 RHS solves and dense addition.
The independent oracle checked the actual lower-packed digest, every
result word, exact original rational residual, operation counters,
authenticated owner identities and real resource receipts.

| Dense order | Actual stored elements | Actual whole CLI, cloud Linux | Logical numerical peak | Paid work credits |
|---:|---:|---:|---:|---:|
| 512 | 262,144 | 0.077267 s | 3,188,736 B | 249,539,011 |
| 1,024 | 1,048,576 | 0.598754 s | 12,668,928 B | 1,892,775,491 |

The packed owner for 1,024 order is 4,198,400 bytes. Each case used seven
actual accepted allocations. All 2,048 output values at 1,024 matched,
including exact bits; NVDENSE1 output SHA256
`b4cbea9852dcf08ce37dc68bee3552c1fbb2afbe8f9c17f800195cf064f844da`.
512-order output SHA256
`68b6ce0c15d5b6b14cd0b841b4171b19cd65c38218576de2555107bd75769d21`.
These are measured synthetic workloads, neither process RSS nor matched
MATLAB comparison or arbitrary-matrix performance guarantee.

[Actual scores](../validation/native-dense-chol-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [Actual 512 receipt](../validation/native-dense-chol-calc-v/actual/true_dense_512/stdout.json)
· [Actual 1024 receipt](../validation/native-dense-chol-calc-v/actual/true_dense_1024/stdout.json).

50/50真实CLI通过（18成功、32明确拒绝）。两个512阶/1024阶样例均为全量存储、
各元素非零的真实合成正定稠密矩阵，实际一次分解、两次独立多列右端求解。
全部输出原始位、原始方程精确有理残差、分解哈希、实际运算计数和资源回执皆
独立核对。1024阶保存1,048,576个元素，优化云Linux整次CLI约0.598754秒，
数值账本峰值12,668,928 B、压缩因子4,198,400 B、七次实际分配。
512阶约0.077267秒。不是MATLAB同机对拍或任意矩阵性能保证。

Final exact-source cloud Linux gate: **1,955 default / 1,991 expanded tests
passed**, zero failures, 88 explicitly ignored. All 20 focused independent
resource/authority checks in standard Debug, optimized and direct 1 MiB
stack passed, including actual allocation/destructor cancellation and
a genuine 256/258-word adoption prefix. 49 acceptance checks and three
strict Clippy configurations passed. Previous 48 CSC, 54 sparse LU and
40 dense LU actual raw receipts remained byte-exact, as did 84/92/29
older schema records and 173 historical raw groups. Earlier large cases
and WAsm 45 projection cases passed. Canonical native artifact:
9,212,960 bytes, below 9 MiB; SHA256
`e06c1a4e48eaf80e548b87c8bef80cfa57ffb11c323352068d5da841934d710e`.

Previous N7b1 exact remote standard CI 8/8 passed (including Windows
quality and dedicated CSC/dense-LU), and opt-in 29/30 completed
successfully. The only remaining Windows native-feature job was cancelled
by the 20-minute job deadline after passing tests and acceptance while
compiling; this candidate raises that Windows deadline to 40 minutes
without dropping any tests. Current remote checks remain pending.

[Actual full gate record](../validation/native-dense-chol-calc-v/actual/ACTUAL-GATES.json).
