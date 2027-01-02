# Primary reusable minimum-norm least squares (N7d3b)

> This is the historical tall-only N7d3b checkpoint. For the current rectangular primary interface and capacity min(m,n), see [N7d4b](NV-NATIVE-CALC-DENSE-QR-RECT-COD.md). The historical evidence below remains unchanged.

The ordinary native typed calculation route exposes a reusable complete
orthogonal decomposition (COD) of the genuine explicitly accepted
column-pivoted Householder QR rank model. It uses the same native
resource context and numerical kernel as [N7d3a](NV-NATIVE-DENSE-QR-COD.md),
not a separate interpreter or normal-equation solver.

## Duplicate-column quickstart

```python
from pathlib import Path
import struct

def dense(name, rows, cols, values):
    assert len(values) == rows*cols
    Path(name).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<'+'d'*len(values), *values))

dense('A.nvdense', 2, 2, [1,0,1,0])
dense('B.nvdense', 2, 1, [1,0])
Path('example.rscript').write_text(
    'F=dense_qr_ranked(A); C=qr_cod_factor(A,F); '
    'P=qr_cod_solve(A,F,C,B); X=qr_solution(P); R=qr_residual(P);')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --result X \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The mathematical minimum-norm result is `[0.5, 0.5]`, unlike the
ranked-basic selected-column result `[1, 0]`. Select `R` to obtain
per-RHS model residual norms from the same genuinely committed pair.
Reuse F and C with different B values, or alias and project the pair
without copying numerical buffers or repeating computation.

### Resource authorization, not a fabricated rank

`qr_cod_factor(A,F,k)` permits an optional source-spelled nonnegative
decimal integer capacity `k`, with `0 <= k <= n`; omitted capacity is
`n`, the shape-derived conservative maximum for this interface.
The exact accepted rank is discovered from genuine F, never inferred
from `k`. If the authenticated actual rank exceeds the capacity,
secondary work is refused before any scan/allocation/debit. A genuine
rank-zero factor can be authorized by `k=0` and retains no fake numeric
secondary owner. The original F may legitimately have been computed
and charged before the rank capacity is checked. The output receipt
reports capacity and actual rank separately.

The plan checked-pre-admits conservatively sized real resources;
actual lower work, numeric owners, pins, and allocations are measured
at the actual accepted rank. The full virtual upper-trapezoid transpose
is never allocated. No numeric hard limit was introduced, although
the caller must authorize its actual resource needs. Logical ledger
peaks are not process RSS.

## Scope and limits

- Ordinary fresh native straight-line typed F64 with `A` canonical
  rank-2 `m >= n > 0`, `B` `m × p`, `p > 0`.
- Explicit COD factor/solve, the previously accepted strict and ranked-basic
  behaviors are still separate; the new COD lane does not silently fall
  back to those other solvers. Structured control flow, persistent/REPL,
  Fast profile, mixed LU/Cholesky/CSC or strict/basic QR are not this COD
  checkpoint's scope. The factor/pair are opaque, not numeric arrays.
- Accepted-model minimum Euclidean norm, not SVD or an exact numerical
  rank certificate. When nonzero directions are dropped by CPQR threshold,
  transformed residual/stationarity guarantee pertains to the accepted
  truncated model, not arbitrary original equations.
- Schema3 plan `native-dense-qr-cod-v1` reports genuine ordered primary,
  COD factor and COD solve operations; actual independent owners and the
  optional secondary receipt are authenticated. Failures retain completed
  prefixes without publishing nonexistent numeric output. No claim of
  MATLAB language parity, arbitrary underdetermined matrices or faster
  performance than MATLAB follows from this checkpoint.

## 简体中文

主计算引擎原生脚本接入复用完全正交分解 COD：
`F=dense_qr_ranked(A); C=qr_cod_factor(A,F); P=qr_cod_solve(A,F,C,B);`
再用 `qr_solution(P)`/`qr_residual(P)` 提取真实解和残差。
对精确相关列，重复列例子的最小范数解为 `[0.5,0.5]`，不是基本解
`[1,0]`。一个主分解、一个真实COD因子可复用于不同右端，不复制完整
转置矩阵，不用正规方程。显式 `k` 只改变真实资源授权上界，不代表
实际秩；实际秩由认证主因子提供，超出授权在二次分解付费前明确拒绝。
秩零无虚构数值所有者，解与残差原子提交。仅承诺已接受的秩截断模型，
暂不承诺任意欠定矩阵、SVD 或 MATLAB 同机性能优势。


## Actual numerical and resource evidence · 2027-01-02

All 72 original independent CLI cases and 7 additional scope guards
passed with the actual Debug and optimized binaries (36 computed,
43 explicit refusals). All 12 actual focused resource tests passed in
standard Debug, O3, and direct optimized 1 MiB process stacks.

The independent rank-two fixture uses fully stored `100000 × 3`
columns `u, 2v, 4u` and two separate `100000 × 2` RHS buffers. Each
invocation actually computes one ranked primary factor and one COD
factor with capacity2, performs two real solves, and projects one of
the four outputs. All solution/residual words, original nullspace and
accepted-model minimum-norm conditions were compared with the independent
exact binary64/Fraction reference.

| Actual selected output | Whole optimized CLI elapsed (cloud Linux) | Paid work | Logical numeric peak |
| --- | ---: | ---: | ---: |
| First solution X | 0.046264 s | 45,437,625 | 8,800,256 B |
| First residual R | 0.040408 s | 45,437,613 | 8,800,256 B |
| Second solution Y | 0.040278 s | 45,437,625 | 8,800,256 B |
| Second residual S | 0.040142 s | 45,437,613 | 8,800,256 B |

Each invocation had 15 actual accepted allocations including the
secondary three real owners (80 bytes total). Actual reserved primary
factor work 27,017,153, secondary COD work 303,959, and each solve
8,008,246; actual selected output bytes are verified. These timings
include file input/output and process startup, are not process RSS
measurements, and are not a MATLAB comparison.

[Independent numerical fixtures](../validation/native-dense-qr-cod-calc-v/README.md)
· [72 primary actual results](../validation/native-dense-qr-cod-calc-v/actual/ACTUAL-CLI-SCORE.json)
· [7 supplemental results](../validation/native-dense-qr-cod-calc-v/supplemental/actual/ACTUAL-CLI-SCORE.json)
· [Full actual receipts, compressed JSON](../validation/native-dense-qr-cod-calc-v/actual/FULL-ACTUAL-SCORE.json.gz)
· [Actual tall X receipt](../validation/native-dense-qr-cod-calc-v/actual/tall100000_X/stdout.json)
· [Independent resource tests](../validation/native-dense-qr-cod-calc-r/README.md).

The measured canonical Linux O3 binary grew from 9,407,752 B (N7d3a)
to 9,502,392 B with the complete script operators and actual receipt
serialization. Its previous 9 MiB binary-only envelope was smaller than
the measured artifact by 65,208 B. The reviewed budget increases only
128 KiB to 9,568,256 B, preserving O3 and all numerical/resource gates.
This is an artifact budget, not a computational data-size limit.


## Final exact-source acceptance

Cloud Linux: **2,027 default / 2,063 all-feature tests passed**, zero
failures, 88 explicitly ignored. The 12 focused resource tests passed
Debug, optimized O3 and direct optimized 1 MiB. All 49 independent
acceptance checks and three strict Clippy configurations passed. All
312 previous primary CLI cases and their archived raw results, including
54 ranked-basic cases, reproduced byte-exact (elapsed timings excluded).
The earlier direct COD 8/14 independent numerical/resource checks
passed in all three modes. All 84/92/29 historical raw records, 173
older cases, twelve actual previous scale checks, three actual
400,000-observation decoded streams, schema8 WASM 45/45 and long schema5/6
passed. Four offline artifacts rebuilt bit-for-bit; canonical native O3
SHA-256 `7ae55f29faf191c9d6759281391fa3f86c01702a7a7af88f7073c62bb8055910`.
Previous exact N7d3a [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822542)
8/8 and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822561)
30/30 Windows/Linux succeeded, new revision CI independently follows.


Remote exact N7d3b: [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180416) 8/8 succeeded; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385) 27/30 succeeded, with three Windows tasks cancelled at job time limits. The Cholesky job reached its 20-minute limit after test/oracle pass markers; mixed-host and sparse LLT passed their normal tests but were cancelled during release compilation, so their complete opt-in checks are not counted as passed. N7d4a extends only those Windows task limits to 40/40/45 minutes (Linux unchanged); no test or numerical gate was removed.
