# Native scheduled physics CLI (N2d2a)

[English](#run) · [简体中文](#中文说明) · [Native schedule](NV-NATIVE-MNA-DRIVEN-SCHEDULE.md)

## Run

The `native-physics` command is a direct, offline entry point to the
native scheduled MNA solver. It does not call the legacy physics command,
silently change a method, or use a reference solution as a predictor.
A binary authored example is in `projects/native-rc-scheduled.nvmna`.

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat native-physics projects/native-rc-scheduled.nvmna \
  --observe 0 --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 4096 \
  --response-bytes 1048576
```

`--observe 0` selects the node voltage in V; `--observe 1` selects the
capacitor branch current in A for this circuit. Save the stream using
normal shell redirection if desired. The explicit user limits are real
admission ceilings, not claimed process RSS or fixed engineering-size
limits. This release uses one worker and a job, with native disk disabled
for stdout. Shell redirection is external to the engine's disk budget.
No external service or Python runtime is required to run the authored
example. To author an editable example file using optional Python stdlib:

```sh
python examples/native_rc_scheduled.py my-model.nvmna
```

The optional writer only serializes an authored SI model, not its answer;
initial guess `[0,0]` is provided once and the subsequent predictor is
the actual previous accepted state. The source is synthetic (R=1 Ω,
C=1 F, initial capacitor 0 V, driven current I(t)=1+t A). Explicit time
targets are 0,1,2,2.5,4,5.5 s with Initial,BE,BDF2,BDF2,BE,BDF2.

The editable text carrier is documented separately in
[Native physics text input](NV-NATIVE-PHYSICS-TEXT.md). The CLI now requests an
explicit 8 MiB OS worker stack for one synchronous computing worker after
argument validation. This reservation is host infrastructure, not numeric
resident memory or an engineering size ceiling. Direct Rust embedding still
uses the caller’s stack; deep debug stack optimization remains separate.

## Typed input: NVMNA001

The file consists of an 8-byte ASCII `NVMNA001` magic and seven little-endian
unsigned-64 counts (64-byte header total): nodes, device count, parameter
word count, independent driven source count, knot count, target count,
initial guess word count. Sections follow consecutively in this order,
with raw little-endian words; no padding or external file reference:

| Section | Type | Word count |
| --- | --- | --- |
| native topology | U64 | 5 × devices |
| packed SI parameters | F64 | parameter count |
| driven device ordinals | U64 | driven source count |
| authored knot times (s) | F64 | knot count |
| authored knot-major drive amplitudes (A or V) | F64 | source count × knot count |
| explicit scheduled target times (s) | F64 | target count |
| method tags | U64 | target count |
| initial guess | F64 | actual solved unknown count |

Each topology record consists of kind, from, to, sense+, sense−.
Nodes are zero-based, ground terminal equals node count, unused sense
fields are U64::MAX. Packed parameters by authored record order use a
single value for R (tag0, Ω), V (1, V), I (2, A), VCCS (3, S), two for C
(4, F and initial V), L (5, H and initial A) and diode (6, Is A and nVt V).
Actual native source validation determines admitted inputs; listed tags
are the native catalogue, not a claim every physically possible circuit
will converge. The solution/guess order is node voltages followed by
V/C/L branch currents in authored record order. Methods: 0 Initial at
ordinal0, 1 BE at first advancing ordinal, then explicit 1 or2 BDF2.
Drive source ordinal selects actual independent V/I device record.

The command uses a single regular file and checked declared size with
actual paid fixed header and typed sectional ingress, directly into real
native owners. F64 must be finite; signed zero is preserved. No unbounded
staging array or legacy numerical path. File errors identify actual
section/offset/index/raw where available. The engine cannot guarantee a
race-free snapshot of an externally modified file.

## Output and refusal

One bounded NDJSON header, one actual accepted state per genuine endpoint,
then a completion marker only on authenticated Done. Each accepted frame
includes actual time, method, lineage and history keys, observed SI value
with preserved raw binary64 bits, selected source sample, nonlinear
counts and physical energy/audit evidence. Physical evidence refers to
the accepted discrete equations, not a continuous-time error estimate.
No fixed-G fields are fabricated for variable-grid intervals.
Input numerical work, source solve work, selector and export work/payload
are independently genuine resource accounting. The footer distinguishes
bytes charged before its own frame, and actual accepted/emitted counts.
There is no accumulated full state matrix or hidden history archive.

Exit0 means the actual requested discrete solve completed; it does not
mean an external measurement or MATLAB reference verified it. Exit2
means invalid input, actual resource/solver refusal or output failure;
there is no success footer. On a late solver failure previously accepted
records remain genuine. On output failure after a numerical commit,
the accepted prefix may exceed the completely emitted prefix, and no
further solver step is attempted. Stdout contains genuine accepted
frames only; stderr gives a compact actual typed diagnostic. A command
interrupted by external termination may have an incomplete stream; a
missing valid completion marker is not success.

## Independent numerical check

The same actual CLI was exercised in debug and optimized builds against
independent rational RC endpoints, not a stored solver answer. At the six
explicit time points 0, 1, 2, 2.5, 4 and 5.5 s, node voltage is respectively
0, 1, 2, 2.5, 4 and 5.5 V; the capacitor branch current is 1 A at every
point (within two binary64 ULP). The example begins from an authored
non-solution guess and each real accepted endpoint requires one correction.
Both builds produced byte-identical observed streams for this frozen suite,
including malformed inputs, signed zero and genuine committed-prefix
refusals. A disabled build was actually invoked and refused before opening
its model. This evidence addresses the stated discrete equations only.

The Linux release gate passed 1,197 default and 1,235 expanded tests
(0 failures, 37 ignored in each), 49/49 existing numerical acceptance
checks, strict default/disabled/expanded Clippy, actual offline WASM and
Node checks. The 10 independent resource tests and two public CLI tests
locally verified direct ingress roles and committed-output failure behavior.
Final release and disabled binaries were independently invoked again.
For N2d2a, Linux CI passed; Windows standard and opt-in CI found a native
RC debug child stack overflow. N2d2b adds an explicit CLI worker stack;
see the text carrier and later verification. No new desktop or browser
usability claim.

## 中文说明

新增 `ruat native-physics` 原生物理命令，直接调用统一时变源计划及
滚动求解，不经过旧物理或旧RK4求解器。上方命令使用仓库内真实合成RC
输入，`--observe 0` 为节点电压V，`--observe 1` 为电容支路电流A。
采用明确的用户资源额度，原生计算并非固定节点数上限；stdout外部重定向
不算引擎已保留磁盘。可直接使用二进制示例；可选Python标准库脚本仅写
输入，实际计算由Rust完成，不引入Python运行依赖。

输入NVMNA001为固定64字节头、真实LE U64/F64连续区段；表格描述
实际原生元件、SI参数、源、时间计划与初始猜测。初始化猜测不是答案，
后续采用真实当前状态。直接按块计价并加载真实数值所有者，不复制整份
模型。输出逐行NDJSON实际物理状态及真实凭证，错误保留已接受前缀，
写出失败不伪称数值回退。退出0表示离散计算完成，不等于外部验证；
退出2为拒绝/错误，无成功完成标记。暂不声称连续时间精度、自适应或
MATLAB性能/全功能替代。人可编辑声明式文件及工作台将复用同一路径。
