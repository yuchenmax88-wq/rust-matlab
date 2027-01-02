# Primary rectangular minimum-norm least squares (N7d4b)

The primary native typed calculation route now uses the same resource-owned
rectangular CPQR and complete orthogonal decomposition (COD) as
[N7d4a's direct host API](NV-NATIVE-DENSE-QR-RECT.md). The source compiler,
sealed plan verifier, owner analysis and execution all participate in the
same contract. There is no new numerical solver, legacy fallback, or
normal-equation construction.

## Quickstart: a consistent underdetermined system

Generate ordinary finite F64 inputs in the native column-major carrier.
The example below is a genuine two-row, three-column matrix with two RHS,
not a square matrix padded with zeros. It is the exact formerly refused
fixture that this checkpoint deliberately migrates to a computed result.

```python
from pathlib import Path
import struct

def write_dense(path, rows, cols, words):
    assert len(words) == rows * cols
    Path(path).write_bytes(b'NVDENSE1' + struct.pack('<QQ', rows, cols)
        + struct.pack('<' + 'd' * len(words), *words))

# A = [[1, 2, 3], [3, 2, 1]]
# B = [[1, 2], [0, 1]]
write_dense('A.nvdense', 2, 3, [1, 3, 2, 2, 3, 1])
write_dense('B.nvdense', 2, 2, [1, 0, 2, 1])
Path('wide.rscript').write_text(
    'F=dense_qr_ranked(A);K=qr_cod_factor(A,F);'
    'P=qr_cod_solve(A,F,K,B);out=qr_solution(P);R=qr_residual(P);')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc wide.rscript --native-input A=A.nvdense \
  --native-input B=B.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The exact mathematical minimum-norm solution columns are
`[-1/6, 1/12, 1/3]` and `[0, 1/4, 1/2]`. Ordinary binary64 returns
the independently verified rounded values. Select `R` for the
per-RHS residual norm of the accepted model; the direct lower arithmetic
and rank decisions are the same as the host API.

## Shared typed semantics and genuine resource admission

| Contract | Meaning |
|---|---|
| Input | Canonical finite real A of shape m×n with m,n > 0; B of shape m×p, p > 0 |
| Rank capacity | Omitted capacity = d=min(m,n); optional explicit nonnegative decimal integer k ≤ d |
| Accepted rank | Determined from authenticated CPQR, never inferred from capacity; full row rank has its genuine distinct reason |
| Factor reuse | Same original A and actual F/C identities, multiple RHS without re-factorization |
| Positive-rank scratch | max(m,n) F64 words; rank zero uses m words and no fictitious secondary numeric owner |
| Outputs | True pair of accepted-model minimum Euclidean norm solutions n×p and residual norms 1×p; projections alias the genuine owners |
| Failure | Compile/admission rejects invalid shape and scope; actual rank above authorized capacity refuses before secondary payment/allocation; cancel/error never publishes an incomplete pair |

The compiler uses source recognition only to preserve early diagnostics.
A sealed plan must itself contain a genuine authorized COD instruction;
a forged or resealed plan with the actual COD operation removed does not
obtain wide-factor authorization. Strict QR and ranked-basic solve remain
tall-only, and the COD lane stays fresh ordinary typed F64. It does not
claim persistent-session/structured/mixed LU, Cholesky or CSC operations,
nor SVD, pseudoinverse or exact mathematical rank. If accepted CPQR
drops a nonzero direction, the guarantee is for the accepted truncated
model, not arbitrary original equations.

The quote bounds logical owner bytes and work credits and is checked
before execution. Actual numeric allocations, scratch capacity, rank,
operation counters, owner IDs and cleanup are accounted in the same
existing schema-3 plan `native-dense-qr-cod-v1`. There is no new
numerical-size constant; the checked declared resource budget still
governs admission. Logical ledger bytes are not physical process RSS.

## Independent actual CLI evidence

The frozen independent suite ran 74 real CLI cases, including 38 computed
cases and 36 intentional refusals. In four independent selected-output
runs, the actual fully stored 3×100,000 rank-two system has two distinct
3×2 RHS matrices. Each run uses one F, one C and two genuine solves; the
selected solution outputs contain 200,000 F64 words each. Across X and Y,
all 400,000 solution words and the four residual norm words are compared
with an independent rounded oracle. The A carrier is 2,400,024 bytes;
each X/Y carrier is 1,600,024 bytes. Measured logical numeric peak is
12,000,160 bytes and 15 accepted allocations. Initial optimized cloud
Linux actual elapsed times for the four CLI streams were approximately
0.066–0.073 s, including process/IO; **not** a same-device MATLAB comparison.
The independent actual-file rational recomputation gave ideal original RSS
`[0, 1/17]` and `[144/17, 0]` for the two RHS sets. Maximum relative
coefficient error was approximately 8.46e-10, nullspace projection error
8.41e-10, normalized stationarity 1.71e-11 and relative residual
norm-square error 2.52e-17. These measure the specific finite ordinary
rank-accepted workload, not a blanket accuracy guarantee.

The old primary 72-case suite remains run: the exact previous
`underdetermined` fixture's input/source bytes are unchanged and it is now
a computed case. Its old refusal is retained in the independent evidence.
All other 71 cases' raw output/receipt/input bytes are compared exactly
(excluding varying elapsed time). A separate genuine mismatch B3×2
against A2×3 still refuses at the COD solve span before numerical work.

- [Independent numerical suite](../validation/native-dense-qr-rect-cod-calc-v/README.md)
- [Independent authority/resource suite](../validation/native-dense-qr-rect-cod-calc-r/README.md)

## 简体中文

主计算引擎现已接通与直接宿主接口相同的矩形欠定最小范数 COD：
`F=dense_qr_ranked(A); K=qr_cod_factor(A,F); P=qr_cod_solve(A,F,K,B);`
再选取 `qr_solution(P)` 和 `qr_residual(P)`。A 可为真实 m×n（m,n>0），
B 必须是 m×p；默认秩容量为 min(m,n)，显式容量只是一项资源授权，
实际秩必须由真实主因子决定。正秩临时空间为 max(m,n)，零秩仅 m，
不分配虚假次因子。一次主分解和一次 COD 可复用到不同右端，
实际解和残差原子提交，原来的严格/基本 QR 宽矩阵边界保持。

上述完整 3×10 万全存储秩2合成算例，真实两组多列右端，
40 万个解数值与四个残差逐位独立核验；每次使用真实 F/C 各一次、
两次实际求解，逻辑数值峰值约 12.0 MB，实际 15 次分配。
初次云端优化 CLI 整体运行约 0.066–0.073 秒（含进程/IO），
不是同机同精度 MATLAB 性能对拍。74 项新真实 CLI 全通过；
历史合法 A2×3/B2×2 的原拒绝用例按最新设计迁移为真实成功，
其余 71 项原始输入/输出/回执字节一致。不同 RHS 行数仍明确拒绝。
只承诺已接受模型的最小欧氏范数，不宣称 SVD、伪逆或 MATLAB 全覆盖。


## Full gates · 2027-01-02

- Native default/expanded tests: **2,060 / 2,096 passed, zero failures**;
  each retains 88 explicitly ignored tests, and 12 previous native scale
  tests are run separately rather than silently counted.
- Independent new R: six private and four public, each Debug, optimized
  and direct optimized 1 MiB stack. Previous rectangular direct API:
  12 R + 11 V, each same three modes.
- New 74/74 CLI; old 72/72 with the one deliberate migration; all other
  390 historical primary raw case groups byte-exact (elapsed excluded).
  All three strict Clippy passes, 49 independent acceptance checks,
  existing schema7/8/9 raw streams, 173 earlier historic combinations,
  genuine prior 100k scale gates, three full 400k observations and 45
  actual WASM cases passed. Four offline artifacts reproduce exactly.
- Canonical native binary: 9,505,112 B within existing 9,568,256 B
  artifact budget, SHA-256
  `98745ac37b3db51989b0a36d2f4d4cafae4aaaf28e833a93a6636ee6ad9fd362`.
  This is an artifact budget, not an artificial numeric-size cap.
- Prior N7d4a GitHub Linux/Windows standard jobs 8/8 and expanded jobs
  30/30 passed; N7d4b remote CI is not claimed before completion.

See the [actual score and raw hashes](../validation/native-dense-qr-rect-cod-calc-v/actual/README.md)
and [actual R harness logs](../validation/native-dense-qr-rect-cod-calc-r/actual/).
