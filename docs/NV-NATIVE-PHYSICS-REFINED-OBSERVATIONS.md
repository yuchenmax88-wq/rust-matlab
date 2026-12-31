# Native physical-refinement recorded observations (N2d5c)

This stage brings the existing bounded driven physical-equation refinement
(N2d5a/b) to the actual native physics command. It does not introduce a
second solver, change physical tolerances, or claim general convergence.

## Run

From a release build in the repository root (synthetic fixture):

```sh
cargo build --locked --offline --release --bin ruat
target/release/ruat native-physics validation/native-physics-refined/fixtures/nonmonotonic_rc.txt \
  --format text --physical-refinement --observe-all \
  --resident-bytes 1073741824 --work-credits 100000000000 \
  --payload-bytes 536870912 --metadata-bytes 1000000 \
  --owner-slots 96 --pin-slots 128 --reservation-slots 48 \
  --input-bytes 67108864 --response-bytes 134217728
```

For the binary carrier, use the matching `nonmonotonic_rc.nvmna` and omit
`--format text`. Use `--observe-range START:COUNT` instead of
`--observe-all` to select a nonempty zero-based contiguous range. The flag
is opt-in and applies only to the range/all native CLI, not the single-value
or live Workbench series command. Without it, the existing strict schema 1/2
commands and refusal semantics remain unchanged.

## Recorded schema 3

The stream uses `native-scheduled-discrete-refined-observations-v3`.
Each accepted state is emitted as a state-begin, optional one repair-evidence
frame, contiguous observation chunks, then state-end. The refinement
evidence includes original and final candidate owner identifiers, the
original storage-law failure witness, actual first audit and nonlinear
counts, eligibility work, and the strict-descent decision. A state without
repair has no repair frame. Acceptance requires the same lower physical
audit; no extra solve is done merely for reporting.

The terminal frame distinguishes accepted and fully emitted prefixes and
active-group progress. A partial output or a refusal is not a completed
state; earlier complete groups remain the prefix. Response, payload and
work limits are enforced, and a refused lower step must not invent repair
evidence. These are recorded claims, not authenticated imported solver
objects. The existing schema-2 recorded viewer and live series decoder
do not yet accept this new schema.

## Independently scored results

The actual CLI produced the following results in debug and optimized
builds. The 66 common stdout/stderr/status files were byte-identical.
The independent Fraction-based scorer checked 14 optimized cases and
1,000,198 scalar observations in aggregate.

| Real case | Observations / frames | Result |
| --- | --- | --- |
| Nonmonotonic RC, both carriers and selections | 18 complete states each; all: 36 values / 57 frames | Original strict refusal at ordinal 8; opt-in passes with exactly one repair record at ordinal 8 |
| Ramp, both carriers | 12 values / 20 frames each | Complete; no repair |
| Ratio / exterior refusals | 4 / 6 values each | True lower two-/three-state completed prefix; no false repair |
| Connected equilibrium, 100,000 nodes / 200,000 unknowns, range | 10 values / 17 frames / 10,599 bytes | Five accepted states |
| Same connected equilibrium, all | 1,000,000 values / 31,262 frames / 86,248,932 bytes | All values independently scored |

Both scale runs used the same actual lower trajectory and 69,599,952
bytes peak on the native resource ledger (not process RSS). The work
difference was exactly 11,999,280 credits, equal to the additional
observation-frame and scalar-read charges. This is not a throughput, memory
RSS, arbitrary dynamic convergence, or MATLAB-performance claim.

Independent resource verification passed four groups in both debug and
optimized builds, including evidence-frame one-short limits, actual sink
and cancellation behavior, typed lower refusal, and resource cleanup.
The full local gates passed: 1,223 default and 1,261 expanded tests (40 explicitly ignored in each), 116 detached inherited native resource checks, 49 acceptance checks, strict Clippy including no-default and expanded builds, optimized CLI, offline WASM and Node checks. The prior strict RC and storage-refusal streams matched exact recorded bytes. The earlier portable Windows source inventory omission was fixed by adding the new source path; the inventory test then passed. New remote CI is a separate gate.

Run the public independent CLI scorer with:

```sh
python -B validation/native-physics-refined/verify_cli.py target/release/ruat --logs /tmp/ruat-refined-proof --scale range
```

Use `--scale all` for the million-value test (requires sufficient space).
The inputs and oracle are synthetic; no private engineering data is used.

## 中文说明

本阶段把既有的同一原生滚动/调度求解器的显式物理修正接入 CLI。
使用 `--physical-refinement` 配合 `--observe-all` 或
`--observe-range START:COUNT`，输出规范 schema 3。文本和二进制
载体均可；不加此开关时，原有严格路径和失败语义保持不变。
只有真正通过原始物理审核且发生修正的状态才有一条修正证据，
记录应有真实完整的状态组才算已输出；传输失败不等于数值接受失败。
当前旧查看器和实时序列接口尚不支持 schema 3，下一阶段接入同一解码基础。

真实非单调 RC 电路两种载体及选择均运行完整 18 步，原第 8 步是
唯一修正；比例和时间边界拒绝仍保留真实前缀。真实连通十万节点、
二十万未知量的平衡模型五步，范围观测 10 个与全量 100 万个数值
均通过独立评分；全量 31,262 帧、86,248,932 字节，两个运行的
原生账本峰值均为 69,599,952 字节（不是进程 RSS）。额外工作量
准确对应多出的观测帧和数值读费用。没有为验收而重复求解或放宽
物理判定，不声称任意大规模动态收敛及超越 MATLAB。独立数值和
资源验证均通过调试/优化版，全量本地默认1223/扩展1261项均通过（各40项明确忽略），独立原生继承资源116项、49项验收、严格Clippy、优化版CLI、离线WASM/Node及旧严格记录逐字节回归通过。远端CI另行验收。
