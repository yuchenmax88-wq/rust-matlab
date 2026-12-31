# Recorded native event plans: bounded Rust schema-5 consumption (N4d3c)

[English](#english) | [简体中文](#简体中文)

## English

### Purpose

The new Rust reader consumes actual schema-5 NDJSON produced by [the native event-plan CLI](NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md). This is the first recorded-data consumption boundary for the editable `NVMNATEXT3` event-plan workflow. It uses the existing canonical, bounded Rust parser, not a second JSON implementation, a new solver, or JavaScript. Older native series decoders, preview interfaces and producer formats retain their existing contracts. The new reader is explicitly schema 5 only and is exposed in `ruat::native_physics_series` with the existing `runtime-scalable-value-experimental` feature.

Recorded values, owners and receipts are untrusted records. The reader verifies internal wire consistency and exact lexical/numerical representation. It does not authenticate an actual solver owner, rerun the physical audit, prove that a stream was produced by RUAT, or certify external numerical accuracy.

### Direct complete-frame API

Use `NativePhysicsEventPlanRecordedFrameDecoderV1` when the embedding caller already owns complete newline-terminated frames, each at most 4,096 bytes including its newline. Its constructor takes one absolute zero-based observation index. `consume_frame(&[u8])` validates one entire frame transactionally and returns an optional typed event. It does not change the decoder on a failed frame. `progress()`, `header()`, `end()` expose actual validated recorded state; `finish()` requires the real parsed End.

Example against the exact independently frozen recorded producer fixture:

```rust
use ruat::native_physics_series::{
    NativePhysicsEventPlanRecordedFrameDecoderV1 as FrameDecoder,
    NativePhysicsEventPlanRecordedEventV1 as Event,
    NativePhysicsEventPlanRecordedOutcomeV1 as Outcome,
};
let raw = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/validation/native-event-plan-recorded-v/fixtures/two_events.ndjson"
));
let mut reader = FrameDecoder::new(2); // absolute node-voltage coordinate 2
for frame in raw.split_inclusive(|&b| b == b'\n') {
    if let Some(Event::Point(point)) = reader.consume_frame(frame).unwrap() {
        println!("{:?} {} {}", point.state.role,
                 f64::from_bits(point.state.time_bits),
                 f64::from_bits(point.value_bits));
    }
}
let end = reader.finish().unwrap();
assert_eq!(end.outcome, Outcome::Complete);
assert_eq!((end.accepted_prefix, end.retained_prefix), (3, 4));
```

The fixture is a static embedded test input; applications reading large files should supply bounded chunks rather than load the entire file. The frame decoder itself does not own an input array or file buffer.

The explicit schema-5 [offline waveform preview](NV-NATIVE-PHYSICS-EVENT-PLAN-VIEWER.md) consumes this same incremental reader.

### Incremental chunk API

Use `NativePhysicsEventPlanRecordedDecoderV1` when bytes arrive incrementally (a file reader, pipe or later offline viewer). The options contain `index: u64` and a positive `input_bytes: u64` ceiling. `feed(chunk, consumer, cancel)` accepts borrowed bytes, potentially split at any byte or frame boundary. It owns exactly one fixed 4,096-byte newline-inclusive assembly buffer and finite decoder state. Every complete frame is validated before callback delivery; UTF-8 is checked after assembly of the full frame. The consumer is synchronous and may return its typed stop. `finish(cancel)` succeeds only on a real, valid End without incomplete groups or buffered suffix. It returns the recorded End outcome (which may be Stopped or Error, not necessarily Complete).

```rust
use ruat::native_physics_series::{
    NativePhysicsEventPlanRecordedDecoderV1 as Decoder,
    NativePhysicsEventPlanRecordedOptionsV1 as Options,
    NativePhysicsEventPlanRecordedConsumerV1 as Consumer,
    NativePhysicsEventPlanRecordedConsumerStopV1 as Stop,
    NativePhysicsEventPlanRecordedEventV1 as Event,
};
use std::sync::atomic::AtomicBool;
struct Display;
impl Consumer for Display {
    fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
        if let Event::Point(point) = event {
            println!("{:?}: {:016x}", point.state.role, point.value_bits);
        }
        Ok(())
    }
}
let raw = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/validation/native-event-plan-recorded-v/fixtures/two_events.ndjson"
));
let cancel = AtomicBool::new(false);
let mut reader = Decoder::new(Options {
    index: 2,
    input_bytes: raw.len() as u64,
}).unwrap();
let mut display = Display;
for bytes in raw.chunks(37) {
    reader.feed(bytes, &mut display, &cancel).unwrap();
}
let end = reader.finish(&cancel).unwrap();
assert!(end.complete);
assert_eq!(reader.progress().decoded.complete_prefix, 7);
```

For a live file, call `std::io::Read::read` into a caller-owned fixed buffer, feed only the actual returned bytes and call finish at real EOF. No callback may retain a borrowed metadata string beyond that synchronous call, unless it explicitly makes its own copy. The reader imposes a real accepted input-byte ceiling, not an arbitrary fixed number of physical states or roster rows. The frame and decoder inline-byte and three metadata role constants are exported, with an exact maximum of fixed simultaneous roles, not a physical RSS/stack promise. Caller-owned input and consumer storage are separate.

### What an event means

| Typed event | Meaning |
|---|---|
| `Header(Header)` | One actual recorded source/structure/drive-owner geometry, knot counts, roster length, time and observation range; decoder verifies selected absolute index lies in the range and derives its actual unit. |
| `Action(Action)` | One fully validated recorded action. Distinct Event and Begin receipt fields remain separate, including a reported Event with no successful Begin. Actual bracket and work evidence are preserved as typed exact integers and bit fields. |
| `StateBegin {state, nonlinear_json, physical_json}` | Validated metadata and the exact borrowed physical/nonlinear JSON object slices from that actual frame (including braces, without the outer field names). This is **not yet a complete group**. No physical receipt reconstructed. |
| `Point(Point)` | The selected coordinate's genuine recorded raw binary64 bits, unit, role and state metadata from a whole validated group, emitted only after its complete StateEnd. All other observed coordinates are checked even though only the chosen point is delivered. |
| `End(End)` | Validated recorded complete/stopped/error outcome, exact actual wire prefixes, reported work and payload, and last committed state time. There must be no active or expected group. |

Both recorded raw identity and chronological semantics matter. A true committed midpoint/fine pair, a retained midpoint/fine candidate pair, and a same-time Event are distinct. The seven groups of the independent two-event producer output contain three committed states (Initial and two Events) and four retained candidates; they have separate wire ordinals even when Event and candidate share a raw time. The candidate is never retroactively promoted to a committed state. The actual R Event switches side at 1/8 s, then L Event at 1/4 s. Completion means the finite declared roster was exhausted and its last Begin committed; not that the final segment was simulated to its end.

The bundled positive fixtures in `validation/native-event-plan-recorded-v/fixtures/` also include `two_events_range.ndjson`, `multichunk.ndjson`, `multichunk_range.ndjson`, `empty.ndjson`, `early_finished.ndjson`, `pending.ndjson` and `incompatible.ndjson`. The genuine pending restart output records two committed states, two retained candidates, one Event and zero fresh Begins before error. A stopped or error footer may be a valid complete *recorded stream*, not a successful complete calculation. The native producer itself retains its actual exit statuses.

### Integrity, resource and error boundaries

The reader checks exact schema and canonical field order, rejects duplicate/unknown/reordered keys and noncanonical syntax, checks integer widths without floating conversion, validates finite raw binary64 and matching decimal bits for every observed value (including unselected), exact selected contiguous chunks of at most 32, raw time and lineage relationships, actual side/method/role/commit fields, Event predecessor and same-time identity, selection and claimed work receipts, genuine expected group grammar, and final counts/status/offsets. A repeated numerical state owner is not automatically invalid: actual repinning can alias. No unavailable data or arbitrary root is inferred.

`Progress.frame_bytes` and `frames` count complete validated frames only. `complete_accepted_prefix` and `complete_retained_prefix` count complete groups only, with `complete_prefix` their total. `actions`, `reported_event_prefix` and `reported_begin_prefix` are validated Action claims; they can lead the complete group counts while output is partial. The incremental `StreamProgress.received_bytes` counts the entire accepted supplied chunk, including a suffix not scanned if a preceding frame fails; it does not claim those bytes were parsed. `delivered_events` increments only after the synchronous consumer successfully returns. A consumer stop leaves the actually validated frame and recorded group progress intact; it does not credit a rejected delivery. An already successful callback remains counted even if cancellation follows. `finished` means input framing and actual footer validation finished, not that the recorded engineering outcome was Complete.

Typed error codes are `InvalidOptions`, `InputLimit`, `FrameExtent`, `FrameSyntax`, `Protocol`, `Selection`, `Value`, `Incomplete`, `Consumer` and `Cancelled`. Offset is the prior fully validated byte boundary (start of the unvalidated frame), or the actual validated frame start for consumer refusal. Missing newline, invalid UTF-8, insufficient input allowance, mismatched state/role/time/bit evidence, incomplete or missing footer, trailing data after End, consumer refusal and cancellation all have explicit failure paths. Incremental errors are sticky: no retry or later callback, no synthetic point or footer. A direct frame decoder is transactional and may receive a corrected frame after a refusal, with unchanged prior progress. Earlier schema1–4 streams are not silently interpreted as schema5.

### Validation and next stage

**Verified cloud-local evidence (2027-01-01):** independent V7/R9 passed on standard Debug, optimized builds and direct 1 MiB optimized execution, using eight actual parent-producing streams, every selected coordinate and exact recorded metadata/borrowed JSON, independent Fraction values, byte/chunk partitions, actual complete/stopped/error endings and strict negative mutations. Fixed inline bounds, exact input caps, transactional refed valid frames, all unselected raw values, consumer stop/cancellation at all 20 actual callbacks, and sticky offset/delivery checks passed. Overall 1,474 default and 1,512 expanded tests, zero failures, 54 ignored; 49 acceptance checks, strict Clippy in three configurations, native release, offline WASM/Node and inherited N4d3b/N4d3a/N4d2 focus/scale regressions. All 162 earlier CLI outputs and all 11 actual schema5 parent stdout/stderr/status inputs matched byte for byte (eight actual nonempty streams, three invalid inputs). Native release SHA-256: `27afa42f549ac80a274414cce3a56144fbaa2896ff5900cc548b0d033c8d61a8`. Previous N4d3b [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53034845374) succeeded, [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53034845395) cancelled. New remote CI tracked separately.

The next separate engineering stage is an offline recorded waveform viewer using this exact Rust reader. This milestone does not add a GUI, new CLI projection mode, live numerical result authentication, MATLAB/Simulink compatibility or a performance comparison.

## 简体中文

### 新增能力

原生事件计划 CLI 已经能输出真实 schema5 的 NDJSON。现在增加一套明确选用 schema5 的 Rust 记录解码接口，复用现有严格解析器，不再造 JSON 解析器，不增加第二套求解器，也不引入 JS 解析路径。已有 schema1–4、旧解码、预览与 CLI 输出协议保持原样。在既有 `runtime-scalable-value-experimental` feature 下，通过 `ruat::native_physics_series` 使用。

该能力检查**已记录数据的内部一致性**，不把记录中的所有者编号、求解收据或数值视为经过认证的原生运行时权限；不重新求解物理方程，不宣称外部对照通过。

### 两种调用方式

- `NativePhysicsEventPlanRecordedFrameDecoderV1::new(index)`：用于调用者已有完整含换行的帧时。每次 `consume_frame(&[u8])` 处理一帧，最大 4096 字节，整个帧解析验证成功才提交解码状态。失败保持上一次真实进度，调用者可提交修正后的帧。最后调用 `finish()`，必须存在真实合法的 End。
- `NativePhysicsEventPlanRecordedDecoderV1::new(Options{index,input_bytes})`：用于从文件、管道或后续离线界面分块读取。每次 `feed(chunk, consumer, cancel)` 接收实际借用字节，可在任意位置切分，内部仅保留一个 4096 字节帧缓冲区及有限状态，不复制整份文件、不保留全部历史状态。最终 `finish(cancel)` 检查真实尾帧、没有未完成状态组或残留字节。

详细可编译 Rust 用法见上方英文代码。选取索引是绝对从 0 开始的坐标，必须在记录的观测范围内；单位依据实际节点数确定为 V 或 A。每帧逐项验证所有声明观测值，即便消费者只提取一个坐标。

消费者实现 `NativePhysicsEventPlanRecordedConsumerV1::consume(event)`。同步传入的 StateBegin 带真实已校验的 `nonlinear_json`、`physical_json` 对象原始借用文本，但尚不代表整组输出成功。只有匹配全部连续观测分块及 StateEnd 后才产生一次 Point。实际用户回调可返回 `NativePhysicsEventPlanRecordedConsumerStopV1` 终止读取；不会自动重试。共享的固定帧、解码器内联字节数和角色元数据上限均有显式常量，不等同操作系统 RSS/栈实测值。

### 记录中五种真实事件

Header 提供真实已记录源、结构、驱动所有者、结点/未知量、转换表和观察范围；Action 提供一项实际记录的动作、阶段、选择、离散括号、Event/Begin 独立提交与工作收据；StateBegin 是完整校验的状态元数据及借用的原始证据对象；Point 代表一组完全验证的已选坐标；End 代表合法记录尾帧。

实际双 Event 合成输出 `validation/native-event-plan-recorded-v/fixtures/two_events.ndjson` 有七组状态：三个已提交（Initial + 两个 Event）、四个保留候选。候选和新侧 Event 即使同一时刻，也具有独立 wire 序号与角色；前驱和谱系严格检查，不将候选追溯成已提交。真实 R Event 在 1/8 s，L Event 在 1/4 s。已完成仅表示有限转换表耗尽且最终 Begin 提交，绝非最后一段已仿真到结束时间。

另有真实多分块、范围选择、空转换表、提前停止、Event 后新段 Begin 失败与 Event 本身失败记录。其中真实 Pending Restart 记录有两个已提交状态、两个保留候选、一次 Event、零次新 Begin。带错误或停止尾帧的记录仍可通过严格解码，但这不是工程运行成功。

### 严谨性与失败语义

严格验证 schema、字段顺序、重复或未知键、整数宽度、所有实际观测数值的 IEEE 位型和十进制值一致、连续分块数量和选择范围、状态角色、方法、驱动侧、同一时刻 Event 与前驱、真实记录的选择和工作收据、尾帧真实前缀与字节数。不把相同的数值所有者 ID 一律拒绝，因为真实复用可能共享数值所有者；不据此宣称来源经过认证。不存在第二次数值求解或物理验收重算。

解码进度把以下概念分开：

- `complete_accepted_prefix` / `complete_retained_prefix`：完整校验的真实已提交组、保留候选组；`complete_prefix` 是两者之和。
- `actions` / `reported_event_prefix` / `reported_begin_prefix`：已完整校验的 Action 声明，可先于实际完整状态组。
- `frame_bytes` / `frames`：完整校验的字节与帧数；`received_bytes`：已接受的整块输入字节，若该块前部失败，未扫描的后部也仅属于“已提供”而非“已验证”。
- `delivered_events`：消费者实际返回成功的次数。若消费者拒绝，已真实校验的记录进度仍保留，但不记为成功交付。取消发生在成功回调之后，已经完成的交付继续计数。
- `finished`：记录输入和真实尾帧已验证，并不等于实际工程结果为 Complete。

错误提供固定代码和实际字节偏移：InvalidOptions、InputLimit、FrameExtent、FrameSyntax、Protocol、Selection、Value、Incomplete、Consumer、Cancelled。增量解码首次错误保持不变，不重放回调，不继续解析，不制造 Point 或 End。无效/缺失换行、超限、错误 UTF-8、错误位型、错误角色或前驱、缺失尾帧、尾帧后附加数据均明确拒绝。

**实际云端本地验收（2027-01-01）：** 独立 V7/R9 在标准 Debug、O3、优化直接1MiB运行全部通过；八份真实生产流所有可选坐标、完整元数据及原始借用JSON、独立Fraction值、逐字节/整帧/不规则分块、真实Complete/Stopped/Error和严格负例。固定内联边界、精确输入限额、错误事务后重放、全部未选值、20个实际回调各类真实消费者停止/取消与首次错误偏移均通过。默认1,474、扩展1,512项零失败、54忽略，49项验收、三套严格Clippy、原生发布、离线WASM/Node及继承N4d3b/N4d3a/N4d2规模回归。162组旧输出及11项真实schema5生产器 stdout/stderr/status（8份非空真实记录、3个无输出拒绝）逐字节保持。原生 SHA-256 `27afa42f549ac80a274414cce3a56144fbaa2896ff5900cc548b0d033c8d61a8`。上轮N4d3b [标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53034845374)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53034845395)取消。新提交远端结果另行记录。

下一阶段将基于同一套 Rust 解码器进行离线记录波形界面开发。当前尚不是新的 GUI、CLI 投影、原生实时权限认证、MATLAB/Simulink 全兼容或性能领先证明。
