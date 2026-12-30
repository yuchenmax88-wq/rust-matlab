# Native scheduled physics: streamed observations (N2d4a)

[English](#run-a-circuit) · [简体中文](#中文说明) · [Text input](NV-NATIVE-PHYSICS-TEXT.md) · [Native host](NV-NATIVE-PHYSICS-DIRECT-HOST.md)

## Run a circuit

The typed physical host can stream a contiguous range of unknowns, or all
unknowns, for each actually accepted discrete simulation state. It uses
the same source, structural model, scheduler, nonlinear correction and
physical audit as the single-observation host. There is no repeated solve
per observed quantity or full state/trajectory copy.

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat native-physics projects/native-rc-scheduled.nvmna.txt \
  --format text --observe-all --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 4096 \
  --response-bytes 1048576
```

Select exactly one of `--observe N` (original schema 1), `--observe-range START:COUNT`
(schema 2, zero-based, nonempty contiguous range), or `--observe-all`
(schema 2). All uses the actual authenticated unknown count. A range is
never clamped. Invalid or overflowing ranges are refused before any
simulation state/header is emitted. Existing binary input is the default;
`--format text` or `--format binary` must immediately follow FILE. All
nine resource/input/response options remain explicit.

## Output protocol

Schema 2 is newline-delimited JSON and has scope
`native-scheduled-discrete-observations-v2`.

| Kind | Meaning |
| --- | --- |
| `header` | Actual source, structure, schedule, policy, selected zero-based start/count. |
| `state_begin` | Authenticated accepted state ordinal and time, method, lineage and true numerical/physical receipts. |
| `observations` | Actual contiguous values, at most 32 per frame; each includes index, unit, binary64 bits and decimal value. |
| `state_end` | This observation group was fully written and flushed. |
| `end` | The real schedule finished; includes actual resource and output prefixes. |

Each begin/chunk/end frame is independently written and flushed. Only a
successfully flushed `state_end` advances the complete emitted-state
prefix. A failed sink, response limit, resource refusal or cancellation
does not retract an already accepted state; the typed error exposes
`accepted_prefix`, `emitted_prefix`, `response_bytes`, active ordinal,
state-begin status, observations emitted, and the actual failed frame
when applicable. Output charge covers the authorized attempted bytes;
an incomplete or unflushed frame is not a completed group. Consumers
must not treat a missing final `end` as a successful simulation.

Native per-frame output work is authorized before the corresponding
range/scalar read: 128 credits for metadata and 128 + 8 per scalar in
each observation chunk. The chunk size is a bounded transport detail,
not a cap on model or observation count. Memory, payload and work budgets
remain caller-configured; they are not process RSS or elapsed-time
estimates. Node-voltage values use V and native branch-current values A.
The existing binary carrier, single-value wire schema and caller behavior
are preserved.

The Rust public API exposes `NativePhysicsObservationSelectionV2` and
`NativePhysicsObservationOptionsV2`, with
`run_native_physics_observation_v2`,
`run_native_physics_text_observation_v2` and matching context-quote
functions in `ruat::native_physics`. The direct interface is synchronous
on the caller thread, without requiring Send.

## 中文说明

N2d4a 为原生统一物理求解器增加多通道输出，不新增第二套求解器。
用户可指定连续零基范围 `--observe-range START:COUNT` 或真实全量
`--observe-all`，原单观测 `--observe N` 保留。文本和二进制都由
同一个真实时间计划、非线性修正与物理审核驱动。

每个真实已接受时间点依次写入状态头、每块最多 32 个实际标量、
状态完成标记。每个标量带索引、V/A 单位、二进制64位原始值及十进制值。
只有成功写完并刷新状态完成标记才算完整输出一个状态；中途取消或
输出失败时保留真实接受/输出前缀、实际失败位置和资源账目。32 是
流式编码块大小，并非电路、未知量或观测总数的限制。

此接口仍是显式离散 Initial/BE/BDF2 仿真，不据此声称任意电路收敛、
自动步长、连续事件定位或 MATLAB/Simulink 功能或性能对等。

## Independently verified execution evidence

Linux direct host: debug 2 MiB and optimized 2 MiB each passed 55
observed simulation cases (1,675 independently scored scalar observations).
Optimized 1 MiB passed 57 cases, 331,681 scalar observations including the
actual connected 10,000- and 100,000-node equilibrium ladders. The latter
emitted 100,001 unknowns at each of three genuine accepted states,
300,003 values in all, with 25,706,320 bytes of output and an actual
ledger peak of 28,800,328 resident bytes (not process RSS). All three
underlying receipts matched the single-observation parent after removing
output-only fields. The work difference was precisely the authorized
per-frame and per-scalar observation fees. These are equilibrium scale
cases and transport verification, not a nontrivial large nonlinear solve
or a MATLAB speed benchmark. The preceding V1 direct 56 cases were also
byte-identical at debug 2 MiB and optimized 1/2 MiB.

中文验收：真实十万节点连通电路在三个有效离散状态共输出 300,003
个未知量观测值，所有索引、位级数值、单位与独立参考一致。
三步底层求解收据与单观测版本相同，新增资源费用与真实分块读取及输出
完全对应。此为平衡解规模和传输边界验证，不代表任意大规模非线性
仿真或 MATLAB 性能对标。

Independent resource verification passed 8/8 groups in debug and optimized
builds, including actual cross-unit ranges, first/second chunk failures,
cancellation, real retired-owner release, and one-short refusal.
V2's typed host metadata shell is 38,430 bytes with a 7,376-byte failure
slot (logical typed scope, not process stack/RSS). V1's shell remains
37,633 bytes; the explicitly reviewed header adapter adds only 448
logical bytes to role 6, with no change to the maximum or old outputs.

Clean Linux default 1,203 and expanded 1,241 tests passed with zero
failures (37 explicitly ignored in each); strict fmt/default/disabled/
expanded Clippy, 49/49 numerical acceptance, actual offline WASM/Node
with 17 FFT vectors and 8,074 bitwise components, and public direct-stack
smoke all passed. Remote [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52853003791) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52853003846) both passed.
