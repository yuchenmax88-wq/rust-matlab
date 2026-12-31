# Native adaptive physical trajectory writer (N3d)

The shared native MNA adaptive controller now drives a direct Rust writer
host. This is a real service over an authenticated source structure and PWL
program, not a scheduled trajectory renamed adaptive. It invokes a genuine
Initial solve, then uses the existing N3c controller and the actual
N3a step-doubling lower transaction; no new solver or generated states.
Existing fixed wire formats V1/V2/V3, successful output bytes and prices
are preserved. Carrier/CLI integration is the next separately verified step.

## Direct interface and actual stream

The dedicated `quote_native_physics_adaptive_observation_context_v1` and
`create_native_physics_adaptive_observation_context_v1` provide an actual
host permit wrapping the controller authority. The free function
`run_native_physics_adaptive_observation_v1` accepts the real job, permit,
authenticated structure/program, input guess pin, authored initial time and
controller policy, actual All or Range observation selection, response byte
cap, synchronous writer, and cancellation. The host solves one true Initial
and consumes it in the real controller. It records Initial acceptance even
if a subsequent Start refuses; no header or fake trajectory is issued
before a valid Initial/start. No fixed schedule is synthesized.

The distinct NDJSON schema 4 scope `adaptive-knot-aligned-discrete` contains:

- `header`: actual source/structure/drive owner IDs, actual authored bounds,
  controller/solver policies and observation scope; no LTE or external
  accuracy claim.
- `round_begin`, actual `trial_step` evidence (if trial exists), `round_end`:
  real knot query/target cap, candidate grids, actual coarse/mid/fine lower
  lineage/physical summaries, actual worst ratio, work receipts, counters,
  outcome/status. A genuine policy stop with no lower trial emits one real
  round, not a fictitious issued attempt.
- `state_begin`, `observations` (chunks of at most32 actual coordinates),
  `state_end`: Initial and genuine committed midpoint/final only. A
  rejection publishes no numeric state; coarse trial evidence is not a
  private trajectory sample. Raw binary64 bits accompany actual represented
  values and units. The host validates actual token lineage, predecessor,
  time/method and owner against the genuine lower receipt.
- `end`: explicit Finished or policy Stopped(code), actual counters, prefix,
  resource evidence and time. A failed lower/output returns an exact typed
  cause and prefix without inventing a successful footer.

Each state and trial-step physical summary now contains the complete actual
`NativeMnaPhysicalReceiptV1` copied from the same accepted lower audit,
including real KCL, storage, power, interval energy and independent diode
W/J. This does not trigger another numerical solve or source scan. Initial
authentic diode count is from that real audit, later actual physical data
must agree. Existing physical and observation formatters are shared.

The real controller commits actual midpoint and final together. The host
increments the accepted state prefix by two **before any sink output** for
that round; only fully written and flushed state-end increments emitted
microstate prefix. Fully emitted round evidence, emitted macro pairs, and
actual controller issued/completed/accepted/rejected counters are separate.
An output failure (including a partial unknown byte write, flush failure,
response cap, one-short work/payload or cancellation) returns actual charged
response bytes, fully flushed bytes, active frame/round/state and successful
observation chunk prefix. It does not claim unflushed bytes were emitted,
roll back prior actual commits, repeat the solver, or silently resume an
incomplete stream. Actual cursor tokens are released on return. The
returned job snapshot is captured while the last real accepted pair remains
live; post-return actual owner cleanup is checked independently.

Frames use the same bounded 4096-byte line and shared actual payload, cap,
writer and observation paths. Authorized work: header128 (144 with diodes),
round_begin256, trial_step128 (192 with diodes), round_end256, state_begin128
(192 with diodes), observations128+8 per actual coordinate, state_end128,
end128. Work paid before data; payload real encoded length before write;
progress is marked only after write+flush, then cancellation is checked.
No unbounded history or numerical copy is introduced by the host.

## Independent actual trajectory and resource verification

The real knot-aware pulse V/R/L model emits Initial plus eight accepted
microstates across four committed macros; final [1,-6,5] matches independent
Fraction, both full and range observations. A genuine ramp rejects its
first attempt then commits five macros, 11 actual states, final
[5.5,-20.59375,15.09375]. A real minimum-step estimator rejection and a
separate short-knot policy stop before any further lower trial both retain
only the genuine three-state prefix; actual issued/rejected counts differ.
The original strict RC Fine StorageLaw lower refusal produces Initial only,
not a temporary coarse/midpoint. A mild genuine diode pulse has actual
full physical category and W/J independently scored using Fraction and
Decimal120, each actual accepted state and trial-step receipt.

Independent resource verification compares manual genuine controller calls,
exact metered output work and payload, owner/allocator/peak, actual cap and
global one-short, nine distinct partial/flush writer failures, and five paid
cancellation boundaries. A genuine 17-node/34-unknown equilibrium uses
actual observation chunks32+2; failure during the second midpoint chunk
retains first32 successful observations, accepted prefix3 and emitted1.
A no-trial short-knot stop has actual one round, zero issued trials and only
the genuine Initial state.

The initial implementation exposed a direct Debug caller stack overflow on
an ordinary 2 MiB thread stack. Larger-stack diagnostics isolated it from
numeric and resource correctness. The fixed implementation uses compact
internal stage failures and a single real rich error slot: only actual
failure materializes the full public diagnostic, rather than repeatedly
copying large nested results through ordinary successful calls. Actual
Debug stack frame measurements for the simultaneously active controller
advance, host advance and top entry fell from 809,800 to 251,296 bytes
(a 69.0% reduction of those measured frames, **not** total stack or RSS).
All six numerical groups/seven runs, seven resource groups and one private
cancellation group now pass on the standard 2 MiB Debug test thread. A
1 MiB Debug diagnostic still refuses by stack exhaustion and is not a
supported Debug stack claim. No numerical tolerance or fee change, unmetered
heap storage, or diagnostic evidence loss was used to fix this.

## 中文说明

N3d 接通真实自适应仿真轨迹的原生输出服务，初始、真实尝试、已接受的相邻中间/终点
状态、拒绝与终止、完整物理审核和实际资源回执统一输出。真实提交的状态数与完整
写出的状态数分开；写入中断时保留实际已提交及已输出前缀，不重新求解或虚构完成。
实际 34 未知量观测分成32+2真实块，第二块写入失败时正确保留第一块32观测。短脉冲
参考、真实缩步、两类最小步长终止及二极管真实 W/J 均实测通过。初次测试暴露 2MiB
线程栈溢出，经过内部紧凑错误路径重构，普通2MiB标准测试真实通过；未以增加测试栈
或降低精度来规避。下一步复用已有二进制/文本输入载体解析和真实 CLI，不另建求解器。
本阶段不宣称完整 MATLAB 兼容或连续时间全局误差认证。

Optimized independent V6 and R7 tests also passed with the actual test
binaries launched on 1 MiB thread stacks (compiled with the normal toolchain
stack). This is a measured lower-stack optimized configuration for these
cases, not a global platform stack cap. The complete actual Debug prologue
measurements and reproducer are in
[stack-frame-r2.md](../validation/native-adaptive-host/stack-frame-r2.md).

An additional transparent post-candidate large-stream verification executes
the genuine connected 100,000-node / 399,999-device physical network with
200,000 unknowns and one actual accepted macro. The bounded synchronous
writer checks every coordinate, actual index/unit/raw bit/value and owner
lineage without retaining the entire output. Initial and two genuine half
states produce **600,000 scalar values**, 18,750 observation chunks and
18,763 actual frames; 52,056,144 actual output bytes. Independent manual
controller work 1,219,807,945 and separately authorized output work
7,201,920 exactly account for the host delta. Actual allocator attempts31
and logical peak69,599,872 bytes agree with the manual genuine computation;
all owners/pins/reservations clean up. Debug and optimized actual runs yield
identical counts, output length, work and peak. The explicit connected
scale optimized gate took 1.95 s on the final source (1.85 s before mechanical lint fixes) on this cloud machine for the complete
manual+stream validation; this is not a general solver throughput benchmark
or MATLAB comparison.

Final local default **1,331** and expanded **1,369** tests passed with zero
failures; 48 explicitly ignored (the new full-stream case was run separately).
Strict format and Clippy default/no-default/expanded, 49 actual acceptance
checks, offline WASM/Node and CLI smoke checks passed. The final optimized
fixed CLI SHA-256 is
`61c66b94d9b87565da0dea7b01bdc475cdc07843c6b8971df4fc74f039958e8a`.
The independent R replay of80 actual fixed-wire parent lanes matched every
byte, returned status, stderr, and real resource fields. This verifies
that the shared observation/physical formatter extraction does not alter
previous successful fixed outputs. Actual direct adaptive host, resource
and connected full-stream tests are added to Linux CI. A remote pass is
reported only after verification.
