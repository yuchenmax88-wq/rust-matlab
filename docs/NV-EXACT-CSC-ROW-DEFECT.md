# Exact represented CSC row defect diagnostic (N1c2a)

## Interface

`JobBudgetV1::exact_csc_row_defect_v1` consumes actual same-job immutable canonical CSC
view A (rectangular r×c), original represented RHS b (r elements) and candidate x
(c elements); returns a real committed `PinnedU64V1` of 9r words and
`NativeCscDefectReceiptV1`. For row i, d=b_i−Σ A_ij x_j and D=|b_i|+Σ |A_ij x_j|,
evaluated exactly on the represented binary64 grid. The nine words are:

1. finite signed nearest-even d, raw binary64 bits;
2. lower mantissa of |d|;
3. lower exponent of |d|;
4. upper mantissa of |d|;
5. upper exponent of |d|;
6. lower mantissa of D;
7. lower exponent of D;
8. upper mantissa of D;
9. upper exponent of D.

Each nonzero magnitude endpoint represents m×2^e with 2^52≤m<2^53 and a
signed i32 exponent sign-extended to u64; zero is (0,0). No f64 multiplication
or division to form the endpoints; D may exceed MAX or fall below minimum
subnormal while remaining a valid exact scaled enclosure. Exact d zero
materializes +0. Exact |d|>MAX or nonzero d rounding to zero is an explicit
typed refusal, with no returned partial output. The first failing row is
the real ascending row index. Inputs may include empty rows/columns,
and source and output identities are actual resource-ledger owners.

## Shared implementation and resources

A real stable row-index plan from CSC indices stores offsets, cursor and
original slot/column pairs, not numerical copies. One scratch U64 allocation
of L=2r+1+2z words and one final U64 allocation of 9r words use one native
two-role reservation; only the latter owner commits. One borrowed exact row
visitor operates on the true indices and numerical input. Each row's
signed dyadic Bins<67> accumulates b and negated original products on grid
2^-2148. If P,N are exact sign-separated accumulators, |d|=|P−N| and D=P+N.
No second per-row accumulator or all-rows Bins table. Products and total
terms fit the fixed mathematical grid for any representable canonical
u64 term count, with checked internal carry. Magnitude extraction uses
normalized top 53 bits and sticky remainder (lower truncation, upper
ceiling including power-of-two rollover), not rounded output magnitude.

Actual work receipt totals L+4c+265z+2575r with
ceil(L/256)+2c+3z+5r actions on complete successful diagnostic. Refills depend on the ordered whole-action schedule (the common WorkPrepay
tops unused credit toward its quantum), not ceil(total/4096). These are
logical resource charges, not CPU timing or a hardware-independent cap.
Input ownership/capacity is deduplicated by real authenticated owner,
and actual allocation, cancellation, row-wise failure and final atomic
commit follow the common ledger. The future solver path uses the same
borrowed row plan and visitor with its own sink without producing this
detailed diagnostic output.

## Scope and verification

Independent exact rational oracle: 29 successful cases, 8 ordered typed
refusals, 38 raw nine-word rows; includes power boundary ties, huge product
cancellation, denominator beyond MAX and below minsub, exact nonzero
rounding refusal, rectangular and empty cases. Actual 100,000 rows×200,000
columns with 200,000 nonzeros: every numerical row compared with its exact
pattern and external Fraction oracle for all four patterns. Five independent
resource groups exercise actual pointers/IDs and capacities, foreign
context/job with colliding IDs, cancellations before/after paid actions,
one-short resident and work, empty shapes and first failing row.

Actual Linux evidence: independent V and R debug/O3 all passed; raw records and the actual 100,000-row witnesses were byte-identical. Public rectangular 4×5 MAX² cancellation retains a minimum-subnormal defect; a 100,000-row cyclic sparse band with 200,000 nonzeros and true b=x owner alias passes every packed row and work/ownership assertion (2/2 debug and O3). Full default 1,181 and expanded 1,219 passed, zero failed, 25 ignored. Strict default/no-default/four-feature Clippy, 49/49, portable source roster and actual offline WASM/Node (17 FFT vectors, 8,074 bitwise components, zero network) passed. Remote [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52728299573) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52728299644) passed.

This is a diagnostic and shared arithmetic provider, not an extra solver,
coupled correction, physical residual/energy certificate, time advance,
or MATLAB equivalence/performance claim. Next stage connects this provider
to expressly selected coupled refinement using the same GMRES, actual
original row scales, robust symbolic ratio comparison, strict original
audit and normalized residual recheck.

## 中文说明

公开接口使用同一任务真实认证的矩形 CSC、原始右端项 b 和候选 x。
返回唯一实际 U64 所有者，每行九字：d 的有符号 binary64 原始位值，
以及 |d| 和分母 D 各自的下界/上界尾数、指数。非零尾数 53 位，指数
独立为 i32；零统一 (0,0)。D 超出普通浮点最大值或小于最小次正规数
仍可真实报告缩放界；不将 D 转为 f64。d 超出有限域或精确非零舍入为零
明确类型化拒绝，无部分输出。空维度、矩形及实际源身份均保留。

一个稳定的行索引计划，实际 U64 暂存 2r+1+2z，输出 9r；单次原生两角色
预留、单一最终所有者提交。每行复用 Bins<67> 保留真实 P/N，|d|=|P−N|，
D=P+N；不复制矩阵数值、不为每行申请累加数组，不复制求解器。实际正常
完整授权 L+4c+265z+2575r，动作 ceil(L/256)+2c+3z+5r；逻辑工作量不是
CPU 时间或固定硬件限制。真实资源准入、所有者去重、取消、拒绝均维持共同底层。

独立精确 Fraction 对拍：29成功、8按序类型拒绝、38行九字；十万行、
二十万列、二十万非零实际矩阵，每行验证精确模式。五组真实资源验证覆盖
原输入身份/容量、同号外部身份、逐动作取消、一短资源、空维度及首个拒绝。
实际 Linux 独立数学和资源 debug/O3 全通过，原始记录及十万行证据逐字节一致；公开矩形 4×5 MAX² 消去保留最小次正规残差，十万阶循环稀疏 200,000 非零元、真 b=x 所有者复用逐行及资源断言通过（debug/O3 2/2）。全量默认1181、扩展1219通过，0失败、25忽略；默认/无默认/四项扩展严格 Clippy、49/49、跨平台源码清单及实际离线 WASM/Node（FFT17、8074位级比对、零网络）通过。补充说明：预付补充次数按真实动作序列计算，不等于总量除以量子取整。远端标准与扩展 CI 均通过。

这是原坐标数值诊断及后续通用修正共用行内核，尚未接入额外修正求解、
时间推进、物理认证，不声称 MATLAB 对等或速度。
