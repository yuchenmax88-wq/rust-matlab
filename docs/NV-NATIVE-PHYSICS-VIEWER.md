# Offline recorded waveform viewer (N2d4c candidate)

[English](#open-a-recorded-result) · [简体中文](#中文说明) · [Native observation protocol](NV-NATIVE-PHYSICS-OBSERVATIONS.md) · [Selected series](NV-NATIVE-PHYSICS-SERIES.md)

## Open a recorded result

The viewer is a standalone, local-file HTML artifact with an embedded
dedicated Rust/WASM bridge. It consumes **raw native schema-2 observation
records**, not the selected-series projection. It invokes no numerical
solver and needs no product network connection. Selecting a different
unknown replays the same local file; it does not calculate again.

Build with the ordinary offline builder and a locally installed Rust
WASM target:

```sh
cargo run --locked --offline --example offline
```

The existing `target/RUAT.html` and new
`target/NativePhysicsViewer.html` are separate standalone files. Open the
latter in a browser and choose one of the genuine synthetic source records:
[RC voltage/current](../validation/native-physics-viewer/rc.ndjson) or
[driven resistor extrema](../validation/native-physics-viewer/resistor.ndjson).
See their [provenance](../validation/native-physics-viewer/README.md).
For a fresh result, run the native CLI once:

```sh
cargo build --release --locked --offline --bin ruat
./target/release/ruat native-physics projects/native-rc-scheduled.nvmna.txt \
  --format text --observe-all --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 4096 \
  --response-bytes 1048576 > rc-observations.ndjson
```

Choose index 0 for voltage or 1 for the capacitor branch current in the
RC example. The viewer shows the selected time/value pairs, exact
binary64 words, unit and source-declared count. Select another index
and click Load / replay. The selected absolute index must be within the
recorded observation range; no clipping or fabricated samples.

## Resource boundary and record authority

The actual file cap, retained point budget and viewport allocation
byte cap are caller-configurable. The browser reads serial local slices
(up to 65,536 bytes), transfers them to the Rust/WASM ingress, and never
parses the raw NDJSON in JavaScript. The same published Rust canonical
decoder validates every actual frame including unselected observations.
The fixed 4,096-byte frame capacity is a wire representation limit,
not a model/target/unknown count cap. The bounded preview stores only
points requested by the caller, actual retained allocation capacity
(not process RSS), and one current extrema bucket.

If declared target count fits the point budget, the preview retains all
genuine selected points. Otherwise it divides ordinal space into
floor(budget/4) buckets and retains actual first, last, minimum and
maximum, deduplicated by ordinal in chronological order. Earliest actual
ordinal wins a numeric extrema tie. No fabricated samples, interpolation
or claim of continuous extrema. Changing the budget replays the local
file. Raw binary64 words remain available in the selected point detail.

CompleteRecorded means the canonical End frame was accepted and the
actual declared local file extent finished without trailing bytes. It is
**recorded data / untrusted origin**, not an authenticated solver receipt
or independent numerical certification. Incomplete/invalid/cancelled
states retain only genuine complete-group prefixes; invalid options and
file clearing drop the prior actual WASM viewport allocation. Browser
transport and asynchronous selection generation are separate from a
numerical solver. No stale prior curve may be relabelled as the new file.
 
## Verification evidence and pending qualification

Actual clean Linux default tests: 1,210 passed / 0 failed / 37 explicitly
ignored, including four public preview regressions; expanded test
configuration: 1,248 passed / 0 failed / 37 ignored. Strict formatting
and default/no-default/expanded Clippy passed. Independent pure
recorded-data tests passed 207/207 in both debug and optimized builds
with byte-identical reports. The dedicated compiled WASM independently
passed 58 real-record cases and public Node smoke. The 49 independent
numerical acceptance cases passed. Independent resource tests passed 9/9
in both debug and optimized builds; 57 inherited resource cases and
prior typed/raw numerical reports were preserved. Existing native release binary and existing
offline RUAT HTML/WASM are byte-identical to the preceding main release
candidate, and previous offline numerical checks passed. The actual
25,706,320-byte / 300,003-observation 100,000-node
record was consumed by the pure decoder with exact selected values and
only three retained points; this is recorded playback validation, not an
arbitrary nontrivial large solve or a speed comparison.

A cloud environment Chromium launch was attempted but the actual browser
binary was missing; the official development-only browser download was
unavailable. The actual graphical Chromium gate is therefore **pending
remote CI execution**. It is a required Linux quality-workflow step
using a pinned test-only Playwright package, ordinary runner Chromium
or its official headless browser, real offline file inputs and
independent V/R checks. Tests inspect displayed actual values,
retention, canvas pixels, byte caps, stale generation, cancellation and
absence of network requests. Screenshots are evidence only after real
browser assertions. No fabricated screenshot is included in this
candidate. The isolated test tooling is not a runtime dependency.

The [first actual Chromium run](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52865887642) passed all 18 independent V graphical/data checks using Chrome 159, with genuine offline screenshots and no external requests. The independent R gate timed out at reselecting the same already-selected local file after an invalid-option replay; the actual Load/replay action is used for this case in the corrected test, retaining all reset/clear/stale assertions and adding observed-state diagnostics. The first-run [artifact](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52865887642/artifacts/18289372745) preserves the passing graphical evidence and failed resource log. The runner lacked Chinese glyphs, so the next test-only runner setup checks its CJK font. The R rerun and full graphical qualification remain pending; no product code or data fixtures changed.

A known upstream numerical limitation remains visible: the independently
authored non-monotonic dynamic R/C exercise actually refuses
StorageLaw at ordinal 8 in the current producer. Eight genuine
complete recorded states are preserved in
[the refusal fixture](../validation/native-physics-viewer/storage-refusal.ndjson)
and are deliberately marked incomplete. The separate driven resistor
18-state exercise is genuinely complete and values/power match its
independent integer reference. No storage-law threshold was weakened
for the viewer.

## 中文说明

N2d4c 是原生波形图形查看器候选，使用和上一版相同的 Rust 规范帧
解码器，通过独立 WASM 读取本地 V2 多观测量 NDJSON。它不调用求解器，
切换不同真实未知量只需重新读取同一结果文件。执行离线构建后打开
`target/NativePhysicsViewer.html`，可直接选择公开合成 RC 或电阻结果。

小规模按真实点完整保留，超出用户设定的视口点预算时按步序号分桶保留
首/末/最小/最大真实取样值，按原序去重，平局取最早实际采样。不会
生成假点，也不把图形预算当成仿真规模限制。完整记录只代表文件结构
完整；外部记录没有真实原生求解回执的权威性。源求解器失败的动态
RC 样例仍保留八个真实状态并明确不完整。

当前实际 Rust/WASM 本地验收通过；由于本云端实际 Chromium 二进制
缺失，改为远端 GitHub CI 实测。首轮真实 Chromium V 图形验收
18/18 通过，独立 R 在无效选项后重选同一文件时超时，已改用实际
Load/replay 动作并保留原有清除、取消、旧异步结果和资源断言。另补
CI 字体检查以避免截图中文缺字。R 复测仍待执行，不冒称已完成全面
图形验收或 MATLAB 性能对拍。
