# Native Workbench selected-series service (N2d4b)

[English](#run-the-service) · [简体中文](#中文说明) · [Native observations](NV-NATIVE-PHYSICS-OBSERVATIONS.md)

## Run the service

The Native Workbench selected-series service is an offline Rust transport
consumer of the same scheduled native physics solver. It requests actual
V2 observations, checks each canonical frame, and projects a selected
absolute index from each complete state group. It does not re-solve the
model, retain an entire trajectory, call a legacy solver, or run a
separate numerical implementation for the Workbench.

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat workbench native-physics-series projects/native-rc-scheduled.nvmna.txt \
  --format text --series-index 0 --series-input-bytes 1048576 \
  --series-output-bytes 1048576 --observe-all \
  --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 4096 \
  --response-bytes 1048576
```

The selected index is zero-based: 0 selects node voltage V and 1 in the
included RC example selects capacitor branch current A.
Use `--observe-range START:COUNT` instead of `--observe-all` to choose
a V2 range, but the selected index must be inside the actual range. The
original `ruat native-physics` single and multi-observation commands
are separate, with unchanged output contracts.

One complete projected point is output per actually flushed raw state
group. Output is newline-delimited canonical JSON:

| Kind | Meaning |
| --- | --- |
| `series_header` | Actual selected index, unit, target count and source observation range. |
| `point` | Real accepted state ordinal, time and value as decimal and IEEE binary64 bits, with index/unit. |
| `series_end` | Actual raw native host returned success, decoder and producer receipts matched, and the selected-series footer was emitted. |

A failed solver, consumer limit, cancellation or output error leaves
only the previously completed projected prefix authoritative. A file or
pipe may contain bytes of a partially written or unflushed frame; such
bytes are not confirmed completed output. The process exit code and
actual typed native return distinguish native solve errors from
consumer projection errors, including a terminal consumer failure after
native success. Never treat a missing successful footer or failed
execution as a fully completed series. The primitive raw decoder
accepts recorded canonical V2 streams for structural validation only;
a recorded footer is not proof of authentic physical or numerical
acceptance.

## Resource and architecture boundary

The decoder is a Rust platform-neutral canonical frame consumer. It
accepts one complete V2 line at a time; validates ordered fields,
integer widths, time/order/range/group relations, and all scalar
raw-bit/decimal values including unselected indices. It retains one
active group's time and at most one selected value. It does not parse
a whole JSON document or allocate a full sampled waveform. The live
adapter accepts fragments into one 4096-byte frame buffer and uses one
bounded projection line; a real output transaction commits each
decoder state only after required downstream write/flush succeeds.

The explicit series input and output byte caps are separate from the
numerical host's resource budget. Received input bytes and committed
raw frame bytes are distinct; the projected byte counter measures full
attempted authorized lines, not the actual number of bytes written
before an I/O failure. These are logical transport quantities, not OS
RSS or elapsed time. There is no model-size or observation-count
constant imposed by this consumer; the file protocol frame capacity
does not restrict the number of frames. No decimation or invented
points are introduced.

The direct synchronous public APIs in `ruat::native_physics_series`
support a non-Send caller writer. The decoder is separately reusable
for a future offline browser or native GUI adapter, so both can share
the same semantics rather than implementing a second decoder. This
stage is a usable CLI transport and library service, not a graphical
Workbench integration yet.

## 中文说明

N2d4b 是统一原生仿真结果接入工作台的第一层：纯 Rust 选定序列
消费服务，通过同一次真实 V2 求解获得波形，检查所有分组和原始
数值，完整状态组刷新成功后只输出所选索引的真实点。不会重新求解、
不会复制全量轨迹，也不会调用旧物理内核。

输入、输出字节预算与数值求解的资源账本分开，4096 字节是协议
单帧边界，不是模型规模限制。仅在原生求解真实成功返回、实际回执
一致且最终输出成功时才完成整个序列。取消、部分写入、容量拒绝均
保留真实的完整状态前缀和独立错误；最终传输失败不篡改原生求解结果。
单独读取外部记录只能验证规范帧结构，不能证明它来自真实原生求解。

本阶段提供 CLI 和可复用库服务；后续浏览器及桌面界面复用同一 Rust
消费层。没有在此声称已实现 GUI、任意大型非线性仿真或 MATLAB 性能优势。

## Independent execution evidence

Linux final candidate: 122 pure/live cases passed at a requested 2 MiB
debug and optimized caller stack, including 40 independently frozen
single-fault canonical frame mutations and retry of the authentic
original frame. Optimized requested 1 MiB passed 134 cases including
actual 10,000- and 100,000-node connected equilibrium streams. The
100,000-node raw stream contained 25,706,320 bytes, 9,386 frames and
300,003 actual observations across three accepted states. Separate
selected-series runs selected index 0 (1 V), index 99,999 (100,000 V),
and branch index 100,000 (0 A) at every state. Actual projected output
was respectively 985, 1,001 and 1,005 bytes; every raw observation was
validated. Each selected run made one genuine V2 host call and its
actual numerical resource receipt, accepted/emitted prefixes and raw
response bytes matched the published original V2 result. These are
equilibrium scale and streaming projection checks, not a general
large nonlinear convergence or speed benchmark.

Eleven independent resource/transaction groups checked exact actual
input and output admission, partial writes and flush failure,
consumer-side and native cancellation, and terminal output failure
with real native success intact. Actual separate inline types on the
tested build: decoder 160 B, live sink 4,496 B, run return 7,488 B,
projection line 1,032 B; these do not represent OS RSS or a summed stack
peak. Inherited V1/V2 typed resource roles and old raw numerical outputs
were preserved. No numerical budget is attributed to the downstream
projection.

中文验收：优化版本1MiB请求栈通过134例，真实十万节点结果流约25.7MB，
逐帧核验300003个观测值。三个独立选定序列的首节点1V、末节点100000V、
电容支路0A均与参考一致，原生回执与之前同输入同选项的真实V2完全一致。
这证明流式单通道提取能力，不是大型非线性收敛或MATLAB性能结论。

Final clean Linux default 1,206 and expanded 1,244 tests passed, zero
failures (37 explicitly ignored in each); strict fmt/default/disabled/
expanded Clippy, 49/49 numerical acceptance, actual offline WASM/Node
regression (17 FFT vectors, 8,074 bitwise components, no network),
public direct-stack and actual clean-release selected-series CLI passed.
Remote [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52859634784) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52859634756) both passed.
