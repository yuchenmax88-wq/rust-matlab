# Reusable CSC LU in the primary typed calculation engine (N7a2)

Sparse linear systems can use the same primary compiler, VM, canonical CSC
source and resource ledger as native SpMV. Explicit factorization creates an
opaque immutable factor value. A factor alias shares the same two real
persistent numerical owners. Each solve authenticates the original CSC
source and factor before borrowing their data; it does not repeat the
factorization or copy the CSC into a dense matrix.

## A small reusable-factor calculation

Create these synthetic files with standard Python (no external dependency):

```python
import struct
from pathlib import Path

def u64(xs):
    return struct.pack('<' + 'Q' * len(xs), *xs)

def f64(xs):
    return struct.pack('<' + 'd' * len(xs), *xs)

Path('A.nvcsc').write_bytes(b'NVCSC001' + u64([2,2,4])
    + u64([0,2,4]) + u64([0,1,0,1]) + f64([1,1,2,1]))
Path('b.nvdense').write_bytes(b'NVDENSE1' + u64([2,1]) + f64([3,2]))
Path('c.nvdense').write_bytes(b'NVDENSE1' + u64([2,1]) + f64([0,1]))
Path('example.rscript').write_text(
    'F=csc_lu(A,4,1,0);G=F;A2=A;'
    'x=csc_solve(A2,G,b,1,0);y=csc_solve(A,F,c,1,0);out=x+y;')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvcsc \
  --native-input b=b.nvdense --native-input c=c.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The exact result is `[3,0]`: the two independent solutions are `[1,1]`
and `[2,-1]`. The factorization is invoked once and the actual solve twice.
Use the existing `--output result.nvdense --disk-bytes 16777216` option
for atomic streamed dense output.

## Explicit policies and scope

- `csc_lu(A,fill,profile,scaling)`: the caller authorizes an exact
  integer fill-slot capacity; profile 0 is ordinary F64, 1 is certified;
  scaling 0 is none, 1 is exact power-of-two row scaling.
- `csc_solve(A,F,b,audit,tol)`: the source must be the authenticated
  original, not a separate equal-byte file; audit 0 is rounded
  componentwise, 1 is exact componentwise; tolerance is explicit finite
  nonnegative relative tolerance.
- A factor is opaque to user scripts and cannot be selected for export.
  The supported boundary is a fresh straight-line primary ordinary-F64
  calculation of square canonical CSC and dense column RHS, with reuse and
  ordinary admitted dense composition. Persistent factors, structured
  sparse control flow, MATLAB format equivalence and arbitrary numerical
  factorization are not claimed.
- Dynamic fill, pivot and residual failures are typed. The certified
  conservative pivot outcome distinguishes a proved zero pivot from an
  unproven one. Exact residual rejection is not downgraded to rounded
  acceptance. Resource payments count actual allocations including temporary
  scratch, lower prepay and actual output, not hypothetical dense storage.

See [the lower numerical kernel](NV-NATIVE-CSC-LU.md), [CSC input wire](NV-NATIVE-CALC-CSC.md)
and [the independent CLI oracle](../validation/native-csc-lu-calc-v/README.md).

```sh
python -B validation/native-csc-lu-calc-v/score.py target/release/ruat target/lu-proof-new --scale
```

## 简体中文

在同一主计算编译器、统一 VM、正式 CSC 数据类型和资源账本中提供可复用的
稀疏 LU 分解。一份原始 CSC、一份不透明的不可变分解、多个独立的右端向量，
不会重复分解或转换成稠密矩阵。上述示例真实数学结果为 `[3,0]`。
分解政策显式指定填充容量、普通或认证精度、是否精确行缩放；求解显式指定
原始矩阵、已认证分解、右端向量、原始方程残差审计和容差。不同文件即使字节
相同，也不能冒充原始矩阵所有者。显式失败不静默降级；认证不能证明的主元
不伪称奇异或成功。资源统计包含实际临时分配。当前范围为主 calc 一次独立
执行、规范方形 CSC、稠密列向量与后续普通计算；不是 MATLAB 全面兼容、
任意稀疏脚本或整体性能领先的声明。

## Actual connected scale and resource evidence (2027-01-02)

The independent actual CLI scorer passed all **54/54** cases, including 18
successful computations and 36 typed rejections. The connected 100,000-order
sparse case used 249,999 actual nonzeros, 49,999 actual fill insertions and
299,998 authorized factor slots. One certified factor and two independent
actual solves proved 100,000 pivots and both original-equation exact residual
bounds were zero. All 100,000 result words, including 3,334 analytically
expected negative zeros, matched the independent IEEE-aware reference.
The optimized whole CLI took 0.229834 seconds on this cloud Linux run;
logical numerical ledger peak was 29,599,880 bytes, actual work debit
712,154,208 credits, accepted allocations 14, streamed result 800,024 bytes
(SHA256 `2dab2bb67894b6ddeaed11963b9cedda4314f7efc6c4db8afe85a5eff058623c`).
This is a specific synthetic sparse workload, not general dense scaling,
process RSS, or a matched MATLAB comparison.

[All actual CLI scores](../validation/native-csc-lu-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [Real factor-reuse receipt](../validation/native-csc-lu-calc-v/actual/pair_p1_d1/stdout.json)
· [Actual 100,000-order receipt](../validation/native-csc-lu-calc-v/actual/true_connected_100000/stdout.json).

独立真实 CLI 54/54 通过：18 项计算成功，36 项类型化拒绝。连通十万阶、
249,999 个非零项、49,999 次实际填充；真实一次认证分解、两次不同右端求解，
10 万主元可证、原始方程精确残差上界为零。全部 100,000 个输出原始位匹配，
包括按 IEEE 754 数学运算推导的 3,334 个负零。优化云 Linux 整次 CLI 实跑
0.229834 秒，数值账本峰值 29,599,880 B，实际工作量 712,154,208 credits，
14 次实际分配。不是整体 MATLAB 性能比较，账本峰值并非进程 RSS。

Final cloud Linux source gate: **1,918 default / 1,956 expanded tests passed**,
zero failures, 88 explicitly ignored; all ten focused independent resource
and authority tests in standard Debug, O3 and direct O3 1 MiB stack.
49 acceptance checks, three strict Clippy configurations, old actual
48 CSC receipts/hashes, 84/92/29 prior schema records and 173 historical
raw groups byte-exact; prior scale and offline WASM 45 projection cases
passed. Canonical native artifact 9,032,896 bytes (under the 9 MiB limit),
SHA256 `e45076b573528a43d8a8a4f9d2da30bff0afe7e238f84993acfb48c3d8ab1c83`.
Previous N7a1 actual cross-platform standard CI 8/8 and opt-in 30/30 passed;
this candidate's remote cross-platform CI remains pending.

[Actual gate record](../validation/native-csc-lu-calc-v/actual/ACTUAL-GATES.json).
