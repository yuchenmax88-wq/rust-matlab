# Native rectangular ranked CPQR and reusable COD (N7d4a)

> The direct host API is now also used by the [N7d4b primary typed calculation route](NV-NATIVE-CALC-DENSE-QR-RECT-COD.md). The checkpoint narrative below records the N7d4a boundary at publication.

The existing native resource-owned ranked QR factor API and reusable
COD now accept finite canonical real F64 rectangular A with both positive
row and column dimensions. For a wide system (`m<n`), the same CPQR
kernel traverses up to `d=min(m,n)` genuine pivots across all remaining
columns. It does not add a distinct solver or a separate matrix language.
Strict full-column-rank QR and ranked-basic solve still reject wide
matrices. This is the direct host foundation; the existing typed CLI
continues to enforce the previous tall shape until its integration
checkpoint (N7d4b).

## Direct API

Use one active job to import A and call
`factor_native_dense_qr_ranked_v2(&A,m,n,...)`. Bind the same genuine A/F
with `factor_native_dense_qr_cod_v1(&A,&F,...)`, or authorize a smaller
explicit capacity through `factor_native_dense_qr_cod_with_rank_cap_v1`.
The capacity is at most `min(m,n)` and cannot substitute for actual
numerical rank; wrong source/authority is refused before a CAP check or
secondary debit. Use `solve_native_dense_qr_cod_v1(&A,&F,&C,&B,p,...)`
for B of shape `m × p`, obtaining the actual immutable solution `n × p`
and one model-residual norm per RHS. F/C are genuinely reusable for
multiple distinct RHS.

For a row `A=[1,2,3]`, `b=14`, the fully row-rank mathematical
minimum-norm solution is `[1,2,3]`. The same CPQR/COD route gives it up
to ordinary binary64 error without forming normal equations. For wide
full-row-rank matrices the actual `FullRowRank` reason (digest code3)
is emitted only when all row-space pivots are accepted, with no
fabricated stopping norm. Existing full-column, threshold and zero-scale
reasons and tall digests retain their exact meanings.

The original packed factor remains `m*n` words, real tau and
permutation each `n`; inactive tau is genuinely padded with positive
zero. T, the transpose of the accepted upper-trapezoid portion, is
virtual and borrows the true original packed source. Positive-rank
wide solve reserves one genuine scratch of `max(m,n)` words: the old
copy action overwrites existing m words and appends remaining n−m
words within the actual admitted capacity. Rank-zero keeps exactly m
scratch words and no numeric secondary factor or unused copy/reverse
work. Output pair is atomically published only after scratch release.

Checked grouped quote is constant-time in shape and is independently
compared against a literal-loop reference. Existing tall prices remain
exact. Caller hardware and actual resource admission, not a numeric
hard ceiling, govern what can be attempted.

## 简体中文

矩形欠定方程（未知数比方程多）现在已在既有 CPQR/COD 直接内核覆盖。
真实秩由最多 `min(m,n)` 主元确定，满行秩时新原因 `FullRowRank`，
原有满列秩/阈值/零秩及哈希不改变。复用真实上梯形转置视图，不分配
完整转置副本；正秩宽矩阵实际临时空间 `max(m,n)`，零秩仍为 `m`，
解和残差两个真实所有者原子提交。只在被接受的数值秩模型上保证最小
欧氏范数，不能称为一般 SVD 或 MATLAB 同机性能比较。当前是直接宿主
API，主脚本的宽矩阵接入属于下一阶段。

## Actual independent wide-matrix evidence · 2027-01-02

11 independent numerical/authority groups and 12 resource groups
passed in normal Debug, O3 and directly executing the optimized test
harness with a 1 MiB process stack. The real `3 × 100000` full-storage
rank-two input uses rows `u, 2v, 4u`, where `u,v` are exactly orthogonal
repeated nonzero sequences; two distinct `3 × 2` RHS matrices use the
same genuine F and C. Every one of the 400,000 solution coordinates
and actual residual words was independently compared at the raw
binary64 level, including original rowspace and accepted-model
minimum-norm checks. Separate full-row-rank and threshold/rank-zero
cases, actual last-row pivot swap, >256 tau padding and copy/cancel
cuts verify rank, ownership, and resource boundaries.

| Actual wide-case operation | Paid work credits | Completed polls | Genuine numeric allocation |
| --- | ---: | ---: | --- |
| Primary ranked factor | 39,504,747 | 1,252,742 | 300,000 packed words + 100,000 tau + 100,000 permutation |
| Secondary COD factor | 16,310,857 | 8,225 | Shared virtual transpose, 100,000 × 2 real packed factor + tau/permutation |
| First two-column RHS solve | 11,807,351 | 5,515 | Actual 800,000-byte scratch and two committed result owners |
| Second two-column RHS solve | 11,807,351 | 5,514 | Actual 800,000-byte scratch and two committed result owners |

The exact wide input does not depend on a reduced-dimension simulation.
The O3 **entire independent 11-group direct test harness** completed
in 0.07 s in this cloud run. This is not a standalone solver timing,
physical memory RSS, or MATLAB comparison. The independent expected
raw words use a losslessly verified repeated representation, not fewer
observed output elements. The actual grouped stats live maxima are
272/360 bytes under the existing 400-byte local role envelope.

[Independent numerical reference](../validation/native-dense-qr-rect-v/README.md)
· [Actual O3 numeric](../validation/native-dense-qr-rect-v/actual/release.log)
· [Actual 1 MiB numeric](../validation/native-dense-qr-rect-v/actual/1m.log)
· [Independent resource contract](../validation/native-dense-qr-rect-r/README.md)
· [Actual resource O3](../validation/native-dense-qr-rect-r/actual/release.log).


## Final exact-source cloud acceptance

**2,050 default / 2,086 all-feature Rust tests passed**, zero failures,
88 explicitly ignored. The 23 focused tests all passed three execution
modes (Debug/O3/direct optimized 1 MiB). All 49 independent acceptance
checks and three strict Clippy configurations passed. All 391 previous
primary CLI cases and every archived raw input/output/receipt reproduced
byte-exact (elapsed timing excluded); includes 79 prior COD cases and
all earlier strict/basic QR paths. The former private `stats(2,3)`
wide-refusal assertion was intentionally replaced by ten independently
verified exact rectangular statistics; strict factor and solve quote
wide refusals remain verified on both legacy and native counters. No
unaffected old assertion was weakened. All 84/92/29 historical raw
records, 173 historical cases, twelve actual previous scale checks,
three real 400,000-observation decoded streams and schema8 WASM45/45
passed. Four offline artifacts rebuilt bit-for-bit. Native O3 binary
9,503,912 B, within existing9,568,256B artifact-only envelope; SHA-256
`1c3770db0a52e1bf871fd62c3a453c6873bcf42e1cb3363413fe508d7661b9cb`.
No product data limit or safety budget was increased for this stage.

Prior exact N7d3b [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180416)
8/8 passed; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385)
27/30 passed, three Windows jobs reached their task limit after normal
tests had passed. The [Cholesky](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385/job/165038923404)
job reached 20 minutes after independent oracle pass markers.
[Mixed-host](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385/job/165038923414) and
[sparse LLT](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385/job/165038923505)
were cancelled during release compilation at 20/25 minutes; the complete
opt-in checks are not counted as passed. N7d4a increases only these
Windows task time limits to 40/40/45 min respectively (Linux unchanged),
without removing any test or changing numerical acceptance. This revision
has its own remote CI.
