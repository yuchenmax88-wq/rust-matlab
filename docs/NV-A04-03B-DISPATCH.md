# NV-A04-03b — explicit common native decomposition dispatcher

[中文说明](#中文说明)

**Scope:** opt-in Rust host dispatch of the existing ordinary finite binary64 LU, CPQR and Cholesky factors. This is an architecture contract, not a new numerical algorithm, automatic solver, language change, timing result or change to the distributed RC.

## One explicit typed interface

`decomposition_v1` unifies selection, resource admission, ownership and result envelopes without replacing the three native implementations. The caller expressly selects one of:

| Algorithm identity | Source shape and domain | Output |
| --- | --- | --- |
| `dense-lu-pp-suffix-v1` | square finite native F64, guarded nonsingular LU | solution |
| `dense-qr-cp-householder-v1` | tall or square finite native F64, numerical full column rank | solution + transformed residual norm |
| `dense-chol-llt-v1` | square finite native F64, original symmetry and numerical SPD guards | solution |

Each explicitly selects profile `ordinary-f64-v1`. No default, AUTO, provider probing, hidden algorithm switch or silent regularization. An indefinite Cholesky request remains a Cholesky refusal even when LU would accept, and a tall LU request remains a shape refusal even when QR would accept. QR's result tag is LeastSquares even for a square input; its residual is still a transformed tail norm, not a general exact residual certificate.

The static capability table describes supported representation and shape rules, not admission of every size, condition or operation. The opaque `FactorHandleV1` moves the existing immutable concrete factor Arc into a tagged by-value enum without an additional Arc, numeric buffer or projection. Its solve selection follows that concrete variant; the caller cannot silently override it. Direct concrete quotes, receipts and diagnostics are held by value in tagged enums; all original fields, raw bits, errors and progress prefixes are preserved. Source identity and provenance accessors delegate without recomputing hashes. Different algorithm digest domains need not coincide. The common condition status is NotEstimated.

```rust
use ruat::runtime_experimental::host::{
    Handle,
    decomposition_v1::{AlgorithmV1, ProfileV1, SelectionV1, AggregateLimitsV1, SolveOutputV1, factor},
};
use std::sync::atomic::AtomicBool;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let selected = SelectionV1::new(AlgorithmV1::DenseCholLltV1, ProfileV1::OrdinaryF64V1)?;
    let a = Handle::dense_f64_nd(&[2, 2], vec![4.0, 1.0, 1.0, 3.0])?;
    let b = Handle::dense_f64_nd(&[2, 1], vec![1.0, 2.0])?;
    let cancel = AtomicBool::new(false);
    let (f, _) = factor(selected, &a, AggregateLimitsV1::default(), &cancel)?;
    let (out, _) = f.solve(&b, AggregateLimitsV1::default(), &cancel)?;
    match out {
        SolveOutputV1::Square { solution: _solution } => {}
        SolveOutputV1::LeastSquares {
            solution: _solution,
            transformed_residual_norm: _residual,
        } => {}
    }
    Ok(())
}
```

## Explicit resource reservation, no hidden work

The dispatcher reserves fixed logical ΔW=256 work credits and ΔP=2048 metadata bytes per job, ΔB=ΔR=0. All existing hard aggregate caps remain unchanged. This metadata charge is conservative and statically bounded by actual active tagged envelope sizes; it is not physical RSS or execution time. A selected quote calls its existing concrete quote once, then adds checked wrapper charges and enforces aggregate B/W/P/R. Execution first checks aggregate capability and wrapper overhead; then it subtracts W/P once and calls the selected concrete method exactly once with the same native inputs and caller AtomicBool. It does not call a quote before execution (the concrete algorithm performs its own preflight), does not perform a second physical scan, does not add a post-commit cancel, and does not fabricate backend progress.

Quote detail and concrete receipt are exact. Aggregate work reserved in the tagged receipt is direct reserved work + 256. The added metadata bytes are explicit; aggregate total payload is a quote field only, not reconstructed from a concrete receipt that does not carry that field. The complete [resource, diagnostic and precedence contract](../validation/runtime-dispatch-v1-resource-prereg.md) and [API contract](../validation/runtime-dispatch-v1-api-prereg.md) distinguish invalid wrapper admission from native errors (including exact native Entry cancellation). Name parsing is bounded, case-sensitive and exact, not arbitrary string processing.

## Actual independent Linux evidence

The public and held-out direct backend references were frozen before the wrapper was implemented. They cover 45 factor attempts (28 computed, 10 arithmetic refusals, 7 admission refusals) and 79 solve attempts (70 computed, six arithmetic and three admission refusals). The independent public and private wrapper tests passed 5/5 and 1/1, and all 275 public +133 private concrete marker records were identical byte for byte to the actual independently checked direct baseline. Geometry, raw X and QR residual words, source/factor provenance, exact concrete quotes/receipts/errors, owner identity, rollback and direct/native producer-consumer handoffs are included.

Focused independent resource/admission verification passed 6/6. Direct LU and the tagged dispatcher executed the exact aggregate work boundary (39,999,744 direct +256=40,000,000) for an identity A108 and positive-stride affine B108×731 in a 111×801 owner. All 78,948 binary64 output words were exactly +1, complete direct receipts matched, including 4,223,718 forward and back term operations each, and 158,979 actual polls. An independent second affine owner fits the direct quote but exceeds the aggregate work cap by one; the quote returns the explicit wrapper work-cap refusal and execution delegates the effective cap to LU, preserving its concrete R_A04_WORK_LIMIT, Entry1 and zero scan/normalization/allocation. This is proof of transparent boundary accounting, not a speed claim.

The actual independent observer checked 96 factor and 55 solve cancellation cuts, 38 zero-delegate name/admission controls, three no-fallback routes and six post-return flag hooks. There was no extra quote or numeric payload copy. The full Linux opt-in suite passed 851 tests, zero failures, two ignored; all-target strict Clippy passed.

### Reproduce the public table

From the source checkout, using Python 3 and the pinned Rust toolchain:

```sh
mkdir -p dispatch-reference
python -I -B validation/runtime-dispatch-v1-reference.py --suite public > dispatch-reference/public.json
python -I -B validation/runtime-dispatch-v1-reference.py --suite mirror > dispatch-reference/mirror.json
python -I -B validation/runtime-dispatch-v1-prepare-table.py dispatch-reference/table.inc.rs dispatch-reference/public.json dispatch-reference/mirror.json
cmp dispatch-reference/table.inc.rs tests/fixtures/dispatcher_wrapper_public_table.inc.rs
cargo test --locked --offline --release --features runtime-factor-dispatch-experimental --test dispatcher_wrapper_public
```

The public table is 26,959 bytes, SHA-256 `9a1e201db11bd308ef0dd412db3fbbf53f37ddcdbca5b989db4c7890884cf5ea`. No held-out vectors or observer implementation are part of the public source.
The optimized public regression passed 5/5. The full feature-off and earlier-feature gates passed with all **14 protected artifacts byte-identical** (default CLI, offline HTML and WASM, earlier runtime CLI and examples, CSC and mixed array examples, LU, QR and Cholesky). Default 733/0/2 plus 49/49 numerical acceptance and offline Node/WASM passed; previous feature suites 810/0/2, 827/0/2, 838/0/2, 842/0/2, 844/0/2 and 846/0/2. Prior public and independently retained raw outputs, diagnostics and exit codes remained exact. Windows CI is a separate gate.

## 中文说明

A04-03b 新增统一的显式分解调度层，三个算法依然复用同一套原生数据、分解因子和数值内核。必须明确选择 LU、列主元 QR 或 Cholesky 及普通 F64 数值配置；不会根据数据猜测算法，不会在 Cholesky 拒绝不定矩阵后自动改用 LU，也不会把 QR 的两个结果悄悄变成一个。没有新增计算内核或语法，原有三个直接接口及诊断仍保留。

统一因子持有原有不可变具体因子而非额外数值缓冲区，输出也可直接进入现有强类型运行时。资源预检采用固定、透明的调度元数据开销：256 逻辑工作量、2048 逻辑元数据字节，数值底层和响应开销均为零。不提高硬上限；只要预算有效，具体后端会收到扣除元数据后的原始预算和同一个取消信号。执行不重复报价、不重新扫描矩阵、不重算数字，其具体错误及实际取消前缀完整保留。总载荷仅在报价中报告，不从没有载荷字段的收据中拼造出来。

实际 Linux 独立对照覆盖 45 组分解和 79 次求解。公开 275、保留 133 条实际直接后端记录和调度版逐字节一致，保留两种原始结果类型、所有原始数值与诊断。独立资源六组验收通过；真实 LU 仿射大右端在总报价恰好 4000 万时执行并得到 78948 个精确的 +1，超过 1 个工作量时按具体报价/执行边界正确拒绝。上述是资源、数据及错误语义的实测，并非性能竞赛或 MATLAB 替代承诺。

96 次分解和 55 次求解的真实取消切点、38 次不调用后端的入口拒绝、3 个禁止回退的分支、6 次返回后的取消信号切换全部通过。Linux 全量新特性测试 851 项通过、0 失败、2 忽略，严格 Clippy 通过。公开参考表与生成脚本可按上方命令复算。

优化构建公开回归 5/5 通过；关闭新特性后，默认 CLI、离线 HTML/WASM 及各旧特性示例共 14 项旧制品逐字节一致。默认测试 733/0/2，49/49 独立数值验收及离线 Node/WASM 通过；旧特性依次 810、827、838、842、844、846 项通过，均 0 失败、2 忽略。原旧版公开与保留回归输出、诊断及退出码一致；Windows CI 独立验收。

下一步在统一调度层上逐步补真实条件估计、秩亏分解和稀疏求解后端；仍须每个算法各自通过数值与真实工程场景验收，不由统一接口自动宣称覆盖。
