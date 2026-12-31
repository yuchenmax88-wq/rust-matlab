# Native adaptive physics: binary and editable text files (N3e)

[English](#run-the-example) · [简体中文](#中文说明) · [Direct writer host and schema 4](NV-NATIVE-PHYSICS-ADAPTIVE-HOST.md) · [Knot-aware controller](NV-NATIVE-MNA-ADAPTIVE-KNOT.md) · [Step-doubling trial](NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md)

Run one actual native adaptive physical trajectory from a local regular file,
without writing a fixed schedule. The new file adapters use the same native
source/structure/drive binding, existing adaptive BE controller, physical audit
and bounded observation writer as the direct Rust host. Binary and editable
text are two input representations of that single engine.

## Run the example

From the repository root, build the current native CLI and run the
[authored V/R/L pulse](../validation/native-adaptive-file/fixtures/pulse.txt).
The voltage source changes from 1 V to 5 V at 0.5 s, then returns to 1 V
at 1 s. The drive knot at 0.5 s must not be crossed by the initial 2 s
step proposal. Initial guess coordinates are node voltage, voltage-source
current and inductor current, in native order.

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat native-physics-adaptive validation/native-adaptive-file/fixtures/pulse.txt \
  --format text --observe-all \
  --initial-time 0 --end-time 2 \
  --minimum-h 0.125 --initial-h 2 --maximum-h 2 \
  --absolute-v 0.125 --absolute-a 0.75 --relative 0 \
  --max-total-attempts 100 --max-consecutive-rejections 8 \
  --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 67108864 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 65536 \
  --response-bytes 1048576 > pulse.ndjson
```

For the identical authored binary input, replace the path with
[`pulse.nvmna`](../validation/native-adaptive-file/fixtures/pulse.nvmna)
and use `--format binary` (or omit the format option). The format option,
if supplied, must immediately follow FILE. On Windows use
`target\release\ruat.exe`; put the command on one line or use the
appropriate PowerShell line continuation.

Use `--observe-range 0:1` instead of `--observe-all` to output only the
node voltage. `--observe-range 1:2` selects both branch currents. START
is zero-based, COUNT is positive and the complete range must be valid.
Selection limits the observation output, not the physical state or the
coordinates used by the actual error indicator.

All ten adaptive policy arguments and all nine budget flags in the command
are mandatory. No scheduled `--observe`, legacy series flags or direction
profile overrides are accepted here. Unknown, conflicting or repeated flags
are errors. Finite decimal policy arguments are parsed without accepting
overflow or erasing a nonzero value to zero. Signed zero is retained.
Domain and physical eligibility are decided by the genuine Initial/controller
path; CLI syntax validation does not assert that a model has a valid solution.

| Policy option | Meaning |
| --- | --- |
| `--initial-time`, `--end-time` | Authored start/end seconds; actual end must be strictly later than start. |
| `--minimum-h`, `--initial-h`, `--maximum-h` | Finite positive step bounds, minimum ≤ initial ≤ maximum. Actual represented grid and equal-half prerequisites still apply; no bound waiver at a knot or endpoint. |
| `--absolute-v`, `--absolute-a`, `--relative` | Voltage/current absolute tolerances and dimensionless relative tolerance of the genuine coarse/fine indicator; absolute tolerances must be strictly positive, relative tolerance nonnegative. These are not the physical audit tolerance. |
| `--max-total-attempts` | Explicit positive maximum issued lower trials. Not a fixed number of output states. |
| `--max-consecutive-rejections` | Explicit positive maximum consecutive indicator rejections; successful commit clears the consecutive count. |

Budgets are the actual native ledger limits: resident numeric bytes,
work credits, payload bytes, metadata bytes, owner/pin/reservation slots,
maximum literal input bytes and maximum charged output response bytes.
The CLI runs one job on one synchronous worker, with disk budget zero and
an explicit 8 MiB OS stack reservation. This is separate from numeric
resident memory and is not a circuit-size limit or an RSS/time guarantee.

## Editable carrier: NVMNATEXT2

The first token is `NVMNATEXT2` followed by exactly six unsigned counts:
nodes, devices, parameter words, driven source count, knot count, guess
words. The example above is supplied as:

```text
NVMNATEXT2 1 3 4 1 4 3
[topology]
V 0 gnd
R 0 gnd
L 0 gnd
[parameters]
0 99.0 V
1 1.0 ohm
2 1.0 H 1.0 A
[driven]
0
[knots]
0.0 s
0.5 s
1.0 s
2.0 s
[amplitudes]
1.0 V
5.0 V
1.0 V
1.0 V
[guess]
1.0 V
-2.0 A
1.0 A
[end]
```

Topology, parameter order/units, finite binary64 conversion, whitespace,
comments and bounded token rules are the existing native text grammar
(see [scheduled text input](NV-NATIVE-PHYSICS-TEXT.md)); the actual
accepted device catalogue and domain are determined by shared native
source and physical audits. Node numbers are zero-based, `gnd` denotes
the declared node count. Each parameter row begins with the actual
topology record ordinal. The `[driven]` list selects actual independent
V/I source records; their authored static parameter is replaced by the
real sampled drive. `[amplitudes]` is knot-major, ordered by selected
source ordinal. Guess coordinates are actual node voltages followed by
branch currents. The guess is an input, not a stored accepted solution.
The six sections and final `[end]`/actual EOF are mandatory. There are
no `[targets]` or `[methods]` sections in this format.

## Binary carrier: NVMNA002

The little-endian header is exactly 64 bytes. All seven count words are
unsigned 64-bit integers. The reserved word at byte offset 48 must be
zero, not a skipped schedule count.

| Byte offset | Value |
| ---: | --- |
| 0 | 8 ASCII bytes `NVMNA002` |
| 8 | Nodes |
| 16 | Device records |
| 24 | Parameter words |
| 32 | Driven source count |
| 40 | Drive knot count |
| 48 | Reserved, must be exactly 0 |
| 56 | Guess words |

The real sections follow in this exact order: packed topology (five
U64 words per device), packed F64 parameters, U64 driven ordinals, F64
knots, F64 amplitudes (knot count × driven source count), F64 guess.
U64 words and IEEE binary64 bits are little-endian. The existing native
device tags, terminals, current-sense ordinal/unused sentinels and
parameter quantities apply (see [native scheduled binary carrier](NV-NATIVE-PHYSICS-CLI.md)).
No target or method words follow the drive table. Extent arithmetic is
checked, actual EOF is required and malformed/nonfinite input is refused.
The six real sections are read into actual native owners; no schedule
owner, fixed time plan, synthetic history or second numerical solver
is constructed.

## Output, stop and failure behavior

Standard output is the same genuine bounded NDJSON schema 4
`adaptive-knot-aligned-discrete` stream as the
[direct writer host](NV-NATIVE-PHYSICS-ADAPTIVE-HOST.md), with header
`format` set to the actual file carrier, `NVMNA002` or
`NVMNATEXT2`. The genuine projected direction-refinement policy,
resource evidence, device/unknown count and actual authored selection
are included in the header. Round evidence contains the true paid
next-knot query, grid candidates, actual coarse/midpoint/fine
trial summaries where a trial occurred, physical audit and indicator,
and honest counters. Observations are from genuine Initial and each
committed midpoint/final, not a coarse trial or a rejected step.
Selected observations contain represented binary64 bits and physical
units. An accepted macro commits two adjacent microstates; a rejection
does not commit them. A policy stop with no actual trial does not
invent trial-step evidence.

| Process exit | Meaning |
| ---: | --- |
| 0 | Genuine controller Finished with a complete footer. |
| 3 | Genuine policy Stopped with a complete footer and explicit stop reason (for example, minimum step or an attempt/rejection limit). The run is not Finished. |
| 2 | Typed invalid option, carrier/extent/unit, numerical/physical, budget, cancellation or output failure. No fabricated successful footer. |

For exit 3, stderr records
`native-physics-adaptive status=Stopped reason=...` and the actual
accepted/emitted prefixes and charged response bytes. In a typed
ingress failure, diagnostics identify actual stage/cause and available
byte/field evidence. Failures after Initial or a controller attempt
report the genuine committed versus fully emitted prefix, actual
charged response and fully flushed bytes, and nested controller or
trial failure when applicable. A partial sink failure may have written
an unknown number of additional bytes: it is not counted as completed
state output. Never use the presence of a partial NDJSON file alone
as evidence of completed simulation.

Binary and text import have distinct actual input work/byte receipts,
but converge on the same bound physical engine and output protocol.
The existing `native-physics` command with `NVMNA001` or
`NVMNATEXT1` remains the distinct fixed-schedule path; there is no
automatic format detection or fallback between these formats.

## Rust embedding and reproduction

The public file API in `ruat::native_physics` exposes
`NativePhysicsAdaptiveFileOptionsV1` and
`NativePhysicsAdaptiveFilePolicyV1`. Use
`quote_native_physics_adaptive_file_context_v1` or
`quote_native_physics_text_adaptive_file_context_v1` for the appropriate
actual file-shell metadata quote, then
`run_native_physics_adaptive_file_v1` or
`run_native_physics_text_adaptive_file_v1` with path, options,
caller-owned synchronous writer and cancellation flag. The structured
error distinguishes genuine ingress from the rich existing direct host
failure; the successful receipt is the same direct host receipt.
No wrapper thread is created by the library; adequate caller stack
is the embedding caller's responsibility.

The repository provides [paired fixtures and policy values](../validation/native-adaptive-file/README.md)
for pulse, ramp with a genuine rejected trial, minimum-step and short-knot
stops, a diode pulse, and a lower RC physical refusal case. The independent
Fraction/Decimal reference scorer can be run against an actual executable:

```sh
python -B validation/native-adaptive-file/verify_adaptive_cli.py \
  target/release/ruat --logs /tmp/numveris-adaptive-file-check --scale
```

The script's `--scale` includes a connected synthetic 100,000-node
case. This is a reproducible verification case, not a universal
nonlinear scalability or performance promise. The adaptive indicator
is a discrete represented coarse/fine comparison, not certified
continuous LTE or global error. These carriers are native offline
formats, not MATLAB/Simulink file or language compatibility.

## 中文说明

N3e 将真实原生自适应控制器接入本地二进制与可编辑文本输入，直接运行
`native-physics-adaptive`，不再要求用户预先生成时间计划。两种输入共享已有的
MNA 原生结构、分段线性驱动、初始状态求解、真实步长试算、物理审核和输出服务，
不存在第二套求解器，也不会在失败时回退到旧引擎。

上文命令可直接使用仓库中的 [V/R/L 脉冲文本](../validation/native-adaptive-file/fixtures/pulse.txt)。
二进制同一模型使用 [pulse.nvmna](../validation/native-adaptive-file/fixtures/pulse.nvmna)
并改为 `--format binary`；Windows 可使用 `target\release\ruat.exe`。
`--observe-all` 输出全部坐标，`--observe-range 0:1` 仅输出节点电压，
`--observe-range 1:2` 输出两个支路电流。选定输出不改变求解规模或误差检查范围。

必须显式提供起点、终点、最小/初始/最大步长、电压/电流绝对容差、相对容差、总
尝试上限和连续拒绝上限，以及命令所列九项真实资源预算。求解器以真实驱动节点和
结束时间为边界，不能为到达节点而偷越最小步长或放宽实际网格条件。自适应误差
指标容差与原有严格物理审核容差相互独立，不以提高前者绕过后者。

文本 `NVMNATEXT2` 首行六个计数依次为节点数、器件数、参数数、驱动源数、
驱动时间节点数和初值坐标数；随后依次为 topology、parameters、driven、
knots、amplitudes、guess 和 end。二进制 `NVMNA002` 使用 64 字节小端
文件头及相同六段数据，第 48 字节的 U64 保留字段必须严格为零。两者均要求
实际 EOF，不接受旧固定计划的 targets/methods 段。

输出为真实 schema4 NDJSON：初始状态、真实尝试及审核、真实接受的中间/终点
状态、终止及实际资源回执。一次接受提交两个相邻微步状态；拒绝时不输出虚构
状态。退出码 **0** 表示实际完成及完整 footer，**3** 表示真实策略停止及完整
footer（不是完成），**2** 表示类型化输入、数值、物理、资源或输出失败。
失败后已提交状态与完整写出状态前缀分开记录；不会重算以伪造完成。
Rust 文件宿主也提供同样的实际报价、结构化错误、输出及取消接口。
旧固定计划命令及对应 NVMNA001/NVMNATEXT1 输入仍是独立入口，不自动混用。

当前范围为真实离散自适应 BE、已支持的原生器件和独立合成对照场景；
不将两种载体等价性冒充 MATLAB 兼容、普遍性能优势或连续时间全局误差认证。

## Actual local verification

Final Linux optimized CLI SHA-256
`b6f821e04a0596612211e82ccc9ae37afd36d5349441406948efb5a708bc4c45`.
The independent source-free Fraction/Decimal scorer passed **82 actual
CLI cases**, including legitimate failures, both carrier formats, full and
selected coordinates, distinct stopped outcomes and malformed inputs.
The 100,000-node connected synthetic fixtures in both carriers contain
200,000 unknowns and produced five authentic accepted microstates (Initial
plus two accepted macrosteps). Selected range output was 23,056 binary-input
and 23,058 text-input bytes; this is not a full-output or speed comparison.
The pulse has nine actual states; the ramp has eleven, including a genuine
rejected attempt before five accepted macrosteps. The strict original RC
Fine StorageLaw refusal emitted only the authentic Initial state and no
fake completion footer.

Independent resource gates: five public and two private groups passed in
ordinary 2 MiB Debug and optimized builds; actual optimized test binaries
also passed with 1 MiB test stacks. Exact six input-owner/read/fee relations,
real partial writer failure, cancellation, EOF extension/truncation, one-short
budgets and cleanup were checked without lowering physical tolerances.
Explicit snapshot and sequential cleanup metadata roles were added; all
82 actual CLI statuses/stdout/stderr remained byte-identical after that change.
All 80 actual historical fixed-wire lanes also matched exact bytes, statuses,
stderr and resource fields; an independent digest replay matched all 80.

Final default **1,338** and expanded **1,376** Rust tests passed with zero
failures, 48 explicitly ignored; 49 actual acceptance checks, strict format
and default/no-default/expanded Clippy, offline WASM generation and six Node
checks, CLI smoke and historical fixed-output gates passed. The actual
N3e carrier and resource gates are included in Linux CI; remote status is
not inferred from local checks. No external MATLAB comparison or universal
continuous-time accuracy claim.
