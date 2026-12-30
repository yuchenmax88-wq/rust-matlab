# Native scheduled physics: editable text input (N2d2b)

[English](#try-the-example) · [简体中文](#中文说明) · [Binary carrier and original native CLI](NV-NATIVE-PHYSICS-CLI.md) · [Direct native host architecture](NV-NATIVE-PHYSICS-DIRECT-HOST.md)

## Try the example

A human-editable offline circuit can now be supplied directly to the native
scheduled MNA solver. No Python, generated binary or legacy simulation path
is required. The text carrier is an input adapter, not another solver.

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat native-physics projects/native-rc-scheduled.nvmna.txt \
  --format text --observe 0 --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 4096 \
  --response-bytes 1048576
```

For the authored circuit, choose `--observe 0` (node voltage V) or `--observe 1`
(capacitor branch current A). The explicit discrete time targets are 0, 1, 2,
2.5, 4, 5.5 seconds, with Initial, BE, BDF2, BDF2, BE, BDF2 methods. The initial
guess is zero voltage and current, not a stored answer. The solver uses its
actual current accepted state on later steps. The actual `--format text`
option must immediately follow FILE; omit it or use `--format binary` for the
existing binary carrier. On Windows use `target\release\ruat.exe`.

## Text grammar, NVMNATEXT1

The first token is magic `NVMNATEXT1`, followed by exactly seven unsigned
64-bit counts: nodes, devices, parameter words, driven source count, knot
count, target count, guess words. Explicit counts let the engine allocate
its real immutable numeric owners once, directly, without buffering the
whole text or silently staging a second model. Section order is deliberate.
Whitespace is space, tab, CR or LF. `#` starts a comment to LF/end; tokens may
span lines, and CRLF or no final newline are accepted. No includes, quoting,
expressions or macros. A token is at most 96 bytes (a lexical representation
limit, not a circuit-size limit).

```text
NVMNATEXT1 1 3 4 1 2 6 2
[topology]
R 0 gnd
C 0 gnd
I gnd 0
[parameters]
0 1000 mΩ
1 1000000 µF 0 V
2 99 A
[driven]
2
[knots]
0 s
6 s
[amplitudes]
1000 mA
7 A
[targets]
0 s
1 s
2 s
2500 ms
4 s
5.5 s
[methods]
Initial BE BDF2 BDF2 BE BDF2
[guess]
0 V
0 A
[end]
```

Each topology record is one of the existing native device kinds (table below),
with two directed terminal numbers; only VCCS adds two sense terminals.
Node numbers are zero-based; `gnd` denotes the declared node count. The
parameter section uses the global zero-based record ordinal followed by its
quantities, in actual topology order. Values use finite decimal scientific
notation and an ordinary atomic SI unit with existing supported prefixes;
compound unit expressions, angles/cycles, affine scales and incompatible
units are refused. The existing unit catalogue supplies scales, including
`ohm`, `Ohm`, `Ω` and micro aliases `u`, `µ`, `μ`. Text conversion is finite
binary64 decimal parsing followed by one represented scale multiplication
(if unity, raw decimal bits). Signed zero is preserved; nonzero input that
would erase to zero or overflow is refused. It is not an exact rational
arithmetic input format.

| Device | Terminal fields | Packed parameters, in order |
| --- | --- | --- |
| `R` | from, to | resistance Ω |
| `V` | from, to | voltage V |
| `I` | from, to | current A |
| `VCCS` | from, to, sense+, sense− | conductance S |
| `C` | from, to | capacitance F, initial voltage V |
| `L` | from, to | inductance H, initial current A |
| `D` | from, to | saturation current A, thermal voltage factor V |

`[driven]` selects the actual independent V/I source record ordinals;
`[knots]` time values in seconds; `[amplitudes]` is knot-major in selected
source order, values V/A according to actual source kind. `[targets]` and
`[methods]` describe the same number of authored times/methods. `[guess]`
contains actual node voltages followed by branch currents in native order.
`[end]` and actual EOF are required. The original source/drive/schedule
binder remains responsible for physical domain, rank, quantity, ordering,
method and other numerical refusals. A malformed deck cannot produce a
successful state. The output is existing NDJSON, with format `NVMNATEXT1`,
actual accepted/emitted prefixes and actual failure stages/byte offsets.

## Scope and resource behavior

The text path reads a single regular file with a fixed-size streaming buffer,
charges literal read bytes and conversion/lookup/write work before those
operations, and writes directly into the same native owners. Explicit
user-supplied limits control admission; allocation capacity, error and
cancellation are genuine. No fixed engineering node/element count is
introduced by this carrier; contiguous allocation/representation,
configured resources and actual solver feasibility still matter.
The byte costs of text and binary differ; neither is a process RSS or
wall-clock speed guarantee. No new dependency, interpreter, fallback, cloud
runtime or second solver has been introduced.

For the CLI, one synchronous computing worker explicitly requests an 8 MiB
OS stack, with the caller parked until the genuine result. This is a host
virtual-stack reservation separate from numeric resident and ledger metadata
limits, not a model-size cap. The direct Rust library API does not move
execution to another thread; embedding callers must supply adequate stack.
Reducing inherited deep debug host/solver stack frames is separate future
work. A failed worker startup or panic never returns success or invents
accepted-prefix counters.

A successful footer certifies
completion of these discrete equations, not arbitrary continuous-time or
MATLAB agreement. Text input does not claim full SPICE or Simulink syntax.

## Actual independent verification

The final text and binary CLI paths were invoked in both debug and optimized
Linux builds. Independent rational/analytic RC and RLC references cover all
five RLC observations, genuine non-solution guesses, signed zero and a finite
minimal subnormal, true ratio/exterior committed-prefix refusals, and 22
malformed text cases. Text and binary accepted rows agree; all frozen output
and error bytes match between debug and optimized. The existing binary
fixture outputs match the published parent byte-for-byte. Ten independent
resource tests exercise actual chunk refills, cancellation, capacity,
conversion, owner sealing, EOF mutation, failure prefix, and exact typed
metadata roles. The default direct test stack passes after replacing the
wide private parser error with a compact internal type. No enlarged test
stack is used for the final evidence.

The actual previous [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52830660042)
and [expanded CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52830659908)
identified native RC debug child stack overflow on Windows. This candidate
fixes the CLI host stack path with one explicit worker; the entire frozen
CLI suite actually ran with 1 MiB and 2 MiB Linux main-stack limits in both
debug and optimized, with outputs identical to the usual stack. The [new standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52838319516)
passed on Linux and Windows; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52838319606)
also passed. The previously observed Windows CLI stack overflow was thus
resolved for these actual CI workloads. Actual clean
Linux gates: 1,199 default / 1,237 expanded tests, zero failures and 37
ignored in each; only two new public test names, no removals; 49/49 numerical
acceptance, strict default/disabled/expanded Clippy and fmt, actual offline
WASM/Node checks (17 FFT vectors, 8,074 bitwise components, zero network). This is not a
claim about arbitrary low-stack Rust embedding, MATLAB speed, or universal
model compatibility.

## 中文说明

新的文本载体可由用户直接编辑，使用上方 `--format text` 命令即可离线
调用统一原生 MNA 时间计划求解器，不需要 Python、生成二进制文件或旧
物理引擎。例程使用 R=1Ω、C=1F 和时变电流源，初始猜测是真实的零
电压/电流；后续用实际接受的当前状态。节点电压或支路电流可通过
`--observe 0/1` 输出真实 NDJSON。原二进制命令仍可用，显式
`--format binary` 等价于省略格式选项。

首部明确节点、元件、参数字数、时变源、采样结点、目标数、猜测字数。
随后按 topology、parameters、driven、knots、amplitudes、targets、
methods、guess、end 顺序输入，表中列明支持的 R/V/I/VCCS/C/L/D 元件。
节点从0编号，`gnd` 是地，参数按实际元件序号和单位输入。支持普通单原子
SI 单位及共享前缀，包括 Ω/ohm、µ/u/μ 等；不兼容的量纲、非有限值、
非零输入转零或溢出均显式拒绝，保留带符号零。输入逐块读取，真实付费后
直接填充原生所有者，不保存整个文件、不重复求解；显式资源额度与实际
算法决定可接受规模，不是固定电路节点上限。错误报告真实阶段、字节偏移
以及接受/输出前缀；成功结束仅表示指定离散工程计算完成，不宣称连续时间
误差、MATLAB全功能兼容或性能优势。

CLI 仅使用一个同步计算线程，明确申请 8 MiB 系统虚拟栈空间，调用方等待
真实结果；该宿主栈配置不计为数值常驻内存，也不是模型上限。Rust 库
接口不隐式切换线程，嵌入方应提供足够的调用栈；共享宿主/求解器深层
调试栈占用仍需后续重构。
