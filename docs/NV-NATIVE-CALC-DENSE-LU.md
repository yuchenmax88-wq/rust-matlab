# Reusable dense LU in the primary typed calculation engine (N7b1)

The primary Rust calculation engine can now explicitly factor a canonical
finite square F64 dense array once and reuse the resulting opaque factor
with independently provided column-major dense right-hand sides. It uses
the existing A04 scaled ordinary binary64 suffix-pivot LU arithmetic,
shared at the actual allocation seam. The legacy A04 wrapper and the
primary job-owned path call the same numerical core.

The primary factor owns two real ledger-tracked buffers (packed numerical
factor and pivot indices); a factor alias shares those same owners.
Each solve authenticates the exact original dense source and factor and
allocates exactly one real output buffer. It neither copies the factor nor
calls the old bounded host wrapper. Equal bytes from a different source
owner cannot authenticate the factor. Explicit resource admission and a
conservative checked prepayment cover lower operations; actual capacity,
actual counts and real owner IDs are reported separately.

## Reuse a dense factor

This synthetic example uses two RHS columns for each solve. The files are
standard little-endian column-major NVDENSE1, with eight-byte magic,
rank-two dimensions and binary64 words.

```python
from pathlib import Path
import struct

def dense(name, rows, cols, values):
    assert len(values) == rows * cols
    Path(name).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<' + 'd'*len(values), *values))

dense('A.nvdense', 2, 2, [0,1,2,1])
dense('B.nvdense', 2, 2, [2,2,4,1])
dense('C.nvdense', 2, 2, [0,2,-2,1])
Path('example.rscript').write_text(
    'F=dense_lu(A); G=F; A2=A;'
    'X=dense_solve(A2,G,B); Y=dense_solve(A,F,C); out=X+Y;')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --native-input C=C.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The exact column-major output is `[3,1,1,1]` (matrix rows `[3,1]`
and `[1,1]`). The actual factorization is called once, actual solve twice.
Select `--output result.nvdense --disk-bytes ...` for atomic streamed
output.

## Scope and numerical contract

- `dense_lu(A)` requires a nonempty square canonical dense F64 matrix.
  The actual ordinary A04 pivot and scaling checks remain in force.
- `dense_solve(A,F,B)` requires the exact authentic source A, the matching
  opaque factor F and a nonempty canonical n×p RHS. A source alias retains
  identity, while independent same-byte files do not.
- This scope is a fresh straight-line primary ordinary-F64 program.
  Persistent factors, mixed dense LU and CSC operations, unsupported
  structured sparse/dense factor control flow, and selection/export of an
  opaque factor are explicitly refused. No fallback.
- The numerical backend reports the actual source and factor digests,
  actual packed/pivot capacities, actual lower counters and explicit
  checked work tariffs. It does not promise a residual certificate or
  condition estimate; an independent oracle tests mathematical results.
- Real cancellation conserves paid work while releasing actual raw or
  prepared holders before their provisional ledger reservations. A
  failed later solve never publishes a partial result file.

[Independent reference and real CLI test procedure](../validation/native-dense-lu-calc-v/README.md).

```sh
python -B validation/native-dense-lu-calc-v/score.py target/release/ruat target/dense-lu-proof-new --scale
```

## 简体中文

同一主计算引擎可执行真实稠密 LU 分解，并对多个独立的多列右端重复求解。
原有 A04 普通 binary64 缩放及主元算法只保留一份数值实现，主运行时通过
真实资源账本持有数值及主元两个不可变所有者，不走旧的静态容量限制包装，
也不复制分解结果。分解必须与真实原始矩阵所有者对应，别名共享身份，
不同文件即便字节相同也不能冒充原始矩阵。每次求解只申请实际一份输出。
上述两个2×2右端的真实数学结果为 `[3,1,1,1]`（列主序）。
普通数值主元检查不等同于原始残差认证或条件数承诺。
显式的工作额度是保守预付款，实际运算计数和实际容量另行列出。取消不退还
已支付工作量，但实际缓存销毁并释放账本资源；后续求解失败不发布输出。
当前只开放主 calc 新启动的普通直线脚本，不宣称完整 MATLAB 兼容。

## Actual numerical evidence (2027-01-02)

The independent actual CLI scorer passed **40/40** cases (16 successful,
24 explicit refusals). Both large cases are genuine full-storage,
strictly row-diagonally-dominant upper triangular dense matrices with
nonzero off-diagonal coefficients and independent varying multiple RHS.
The actual LU executes its existing complete numerical loops. Each case
uses one actual factorization, two actual n×2 solves and a dense addition;
the resulting words, digests, counts, original rational residual and
resource accounting are checked independently.

| Dense order | Actual stored elements | Actual full CLI on cloud Linux | Logical numerical peak | Paid work credits |
|---:|---:|---:|---:|---:|
| 512 | 262,144 | 0.145937 s | 4,239,360 B | 289,615,414 |
| 1,024 | 1,048,576 | 1.065143 s | 16,867,328 B | 2,232,046,398 |

The 1,024-order result has 2,048 actual binary64 elements, all checked
against the independent reference; NVDENSE1 output SHA256
`b4cbea9852dcf08ce37dc68bee3552c1fbb2afbe8f9c17f800195cf064f844da`.
The 512-order output SHA256 is
`68b6ce0c15d5b6b14cd0b841b4171b19cd65c38218576de2555107bd75769d21`.
Both use eight actual accepted allocations including inputs, persistent
factor and result owners. The numerical ledger peak is not process RSS.
These are explicit synthetic workloads, not a general dense performance
guarantee or matched MATLAB comparison.

[Actual scores](../validation/native-dense-lu-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [Actual 512 receipt](../validation/native-dense-lu-calc-v/actual/true_dense_512/stdout.json)
· [Actual 1024 receipt](../validation/native-dense-lu-calc-v/actual/true_dense_1024/stdout.json).

40/40真实CLI通过（16成功、24明确拒绝）。512阶及1024阶都是全量稠密存储、
严格行对角占优、具有大量非零非对角项的真实合成上三角矩阵。每份实际一次分解，
两次不同的多列右端求解，全部输出及独立原方程残差核对。1024阶保存
1,048,576个元素，真实优化云Linux整次CLI约1.065143秒，数值账本峰值
16,867,328字节。512阶约0.145937秒。不是同机MATLAB对拍或任意矩阵性能保证。

Cross-platform regression note: N7a2 remote Windows standard and opt-in
tests reported a real test-fixture path collision, where physical files
named `B` and `b` refer to the same file on a case-insensitive Windows
filesystem, replacing the expected dense RHS before the numerical test.
Both affected fixture paths now use a distinct `B-distinct-source.csc`
name. Script variable names, mathematical inputs and all assertions remain
unchanged. The corrected targeted Linux tests passed; the new remote
Windows run must verify the fix. No cross-platform success is inferred
from local runs.

Final exact-source cloud Linux gate: **1,933 default / 1,971 expanded tests
passed**, zero failures, 88 explicitly ignored. All 15 focused independent
resource/authority checks passed in Debug, O3 and direct O3 1 MiB stack,
including genuine allocation/preparation cuts, 22 poll/commit cuts,
actual storage-address identity, a cancellation after 256 of 258 adoption
words and compiler seal mutations. 49 acceptance checks and three strict
Clippy configurations passed. Previous actual 48 CSC and 54 sparse LU
receipts/hashes remained byte-exact, as did 84/92/29 earlier schema records
and 173 historical raw groups. Earlier scale and offline WASM 45 projection
cases passed. Canonical native artifact: 9,115,536 bytes, below 9 MiB,
SHA256 `2416c48399d67de3ee1f05477e683a71fc9e5ed498199608c23bbb2b42a05060`.
Remote cross-platform checks remain pending for this candidate.

[Actual full gate summary](../validation/native-dense-lu-calc-v/actual/ACTUAL-GATES.json).
