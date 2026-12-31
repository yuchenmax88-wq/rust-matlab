# Recorded event plans: offline waveform viewer (N4d3d)

[English](#english) | [简体中文](#简体中文)

## English

### Open an actual result

Build the standalone viewer from the repository root:

```sh
cargo run --locked --offline --example offline
```

Open `target/NativePhysicsViewer.html` in a browser that supports WebAssembly, without a network connection. Choose **Event plan schema 5** in Recorded schema; select an actual NDJSON result from `ruat native-physics-event-plan` (see the [CLI guide](NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md)). The default Native schema 2/3 mode is unchanged. The two formats require explicit selection; a mismatch is rejected, not silently reinterpreted.

Try a genuine synthetic recording in `validation/native-event-plan-preview-v/fixtures/two_events.ndjson`: select index 0, budget 12 or higher, and load. There are seven complete groups: one committed Initial, four retained candidates, and two committed Events. The orange triangles indicate retained candidates, the blue circles ordinary committed states, and purple diamonds Events. Toggle **Wire ordinal** to inspect the different states recorded at an identical raw time. Sample inspection uses the zero-based retained position and reports the actual wire ordinal, role, commitment, side, action, lineage, predecessor, time and value bits. This is discrete playback, not a continuous interpolated trajectory or simulation.

The independently authored longer test `twentyfour_events.ndjson` contains 24 actual alternating Event/Begin transitions, 73 complete state groups (25 committed and 48 retained candidates), 48 actions and six observed coordinates. With point budget 12, the viewer preserves bounded actual representatives across the three role classes. It never promotes a candidate, combines two distinct equal-time states, or invents continuous extrema. For the exact archived numerical input and independent Fraction oracle, see `validation/native-event-plan-preview-v/producer/`. The genuine parent producer emitted 269 newline-terminated frames, 189,851 bytes; SHA-256 `d36b90fb39a68d0a1f2ecbb35bf9003bbfd34e294519843411987c3e6160ec22`.

### Bounds and truthfulness

The new Rust preview uses the existing [strict Rust incremental schema-5 decoder](NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md), one fixed 4,096-byte frame assembly buffer, and one Vec reserved exactly once after a genuine valid Header. The browser supplies local File slices of at most 65,536 bytes. User limits govern input bytes, retained point budget (minimum 12), and actual admitted viewport capacity in bytes. The viewport cap is not a process RSS limit. A failed allocation or one-byte-short viewport is a typed refusal, not a truncated successful plot.

State count is not known from the Header. The preview begins with exact wire ordinals; if the next representative would exceed the admitted budget, it doubles the ordinal bins and compacts the existing real representatives in place. Each bin independently retains actual first, last, sampled minimum and sampled maximum within the ordinary committed, retained candidate and Event classes; earliest ordinal wins numeric ties, and only identical wire ordinals deduplicate. No extra run-sized vector or hidden solve is created. Exact mode is reported only when all delivered samples are retained. Counts for validated complete groups, actual reported actions/Event/Begin, delivered callbacks, and the sampled points are separate.

Complete-recorded, stopped-recorded, and error-recorded are distinct statuses after true footer validation and file extent. A genuine RestartPending error can report a committed Event followed by a failed Begin. Incomplete, invalid and cancelled files retain only previously delivered whole groups; decoded End alone cannot imply complete playback. The finite roster's completion is not the final segment's full simulation. Recorded data are untrusted; the viewer validates wire consistency, not actual ownership or external accuracy.

### Native API

`ruat::native_physics_preview::NativePhysicsEventPlanPreviewV1` takes `NativePhysicsEventPlanPreviewOptionsV1 { index, point_budget, file_bytes, input_bytes, viewport_bytes }`. `feed(chunk, &AtomicBool)`, `finish(&AtomicBool)`, and `cancel()` return a typed sticky status. `progress()`, `header()`, `end()`, `last_action()`, and `point(retained_position)` expose actual recorded state, not reconstructed data.

The standalone browser routes explicitly to `nv_view_event_*` WASM exports for schema 5. The legacy `nv_view_*` symbols remain available under the old mode. The same ingress array serves both; reset releases the prior preview before a new one is admitted. No JavaScript frame parser, network fetch, new solver, dependency or external accuracy claim was added.

### Verification status

Local verification passed: 1,485 default and 1,523 expanded tests, zero failures (54 explicitly ignored), 49 independent acceptance checks, all three strict Clippy configurations, ten independent focused Rust tests in Debug/O3/direct 1 MiB stack, 100,003 in-memory mathematical sample controls across three budgets, and 32 actual WASM ABI cases. The native CLI ELF is byte-identical to its parent (SHA-256 `27afa42f549ac80a274414cce3a56144fbaa2896ff5900cc548b0d033c8d61a8`); all 80 + 82 + 11 actual previous producer outputs, diagnostics and exit statuses, plus the independently scored long recording, replay byte-for-byte. The standalone viewer HTML SHA-256 is `66ec220a5bd6db446404eeddabac1082a78bdecd996ab98dc774af8eddb4a0ba`; WASM SHA-256 is `dc46085381e8a9abcc899d3f193600d0b66504f49b499de9ac6ca9f81286e45d`. The actual [offline Chromium browser gate](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53047426219) passed with Chromium 159.0.8154.112, 16 independent V cases and independent resource/transport checks, zero external requests or page errors. The first attempt exposed a same-file chooser replay test-harness defect; the test-only follow-up explicitly uses the real Load button and preserves all original assertions. Actual long-file reading used three slices (at most 65,536 bytes), 73 complete groups, budget 12 and 11 retained samples (1 ordinary, 5 candidates, 5 Events), actual viewport capacity 2,112 bytes. The original Windows standard job passed; the full retry Ubuntu and Windows standard CI also succeeded (opt-in CI separate). This is a development-source change, not a new stable release or a MATLAB compatibility/performance claim.

### Actual browser screenshots

![Two-event exact time view](assets/native-event-plan-time.png)

![Two-event ordinal view](assets/native-event-plan-ordinal.png)

![True pending restart error](assets/native-event-plan-pending.png)

![Actual bounded 24-event playback](assets/native-event-plan-decimated.png)

Independent evidence: [V real browser cases](../validation/native-event-plan-preview-v/browser-evidence.json) and [R actual resource/file evidence](../validation/native-event-plan-preview-r/browser-evidence.json).

## 简体中文

### 打开实际结果

在仓库根目录执行：

```sh
cargo run --locked --offline --example offline
```

离线打开 `target/NativePhysicsViewer.html`。在“记录格式”选择 **Event plan schema 5**，导入 `ruat native-physics-event-plan` 真实输出的 NDJSON（[命令行指南](NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md)）。旧 schema 2/3 仍为默认模式；格式选错会拒绝，不自动降级。

试用真实合成样例 `validation/native-event-plan-preview-v/fixtures/two_events.ndjson`，选绝对坐标 0、点预算至少 12。真实七个状态组包含一个初始状态、四个保留候选和两个已提交事件。蓝圆为普通已提交状态，橙色空心三角为候选，紫菱形为事件。横轴切换为“记录序号”可以看到同一原始时间的不同状态，样本检查显示真实序号、角色、提交状态、方向、动作、谱系、前序、原始时间和值位型。不连接为连续曲线，不重新仿真。

独立编写的长样例 `twentyfour_events.ndjson` 实际完成 24 次交替 Event/Begin，73 个完整状态组（25 已提交、48 保留候选）、48 动作、6 观察坐标。点预算 12 时仍按三类分别保留真实代表点。原生产器实测输出 269 帧、189,851 字节；其 SHA-256 为 `d36b90fb39a68d0a1f2ecbb35bf9003bbfd34e294519843411987c3e6160ec22`。原始独立工程和 Fraction 验证参考位于 `validation/native-event-plan-preview-v/producer/`。

### 资源和结果边界

界面使用统一的 [Rust schema-5 记录读取器](NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md)，单个 4,096 字节组帧缓冲区，真正有效 Header 后只分配一次采样 Vec；本地文件每次读取至多 65,536 字节。输入、点数预算（至少 12）及真实采样分配字节上限由用户指定，不表示整个进程 RSS。额度不足或分配失败明确拒绝。

事先不假定轨迹状态数。最初逐序号精确保留，预算不够时自动将序号桶跨度加倍，原位压缩；每桶按普通已提交、保留候选、事件三类独立保留实际首尾及样本极值，并列取最早序号，仅相同序号去重。不会合并同刻不同状态或构造插值极值。真实完整组、已报告动作/Event/Begin、成功交付回调与采样点数独立显示。

真实文件长度和有效结束帧共同决定记录完整、记录停止或记录错误。RestartPending 可真实报告 Event 已提交而新 Begin 失败。不完整、无效或取消只能绘制此前实际交付的完整组；单独读取 End 不等于完整。有限计划结束也不等于最后一段仿真结束。结果读取不证明真实求解器所有权或外部数值精度。

Rust 面向调用者提供 `NativePhysicsEventPlanPreviewV1`、Options、`feed/finish/cancel`、`progress/header/end/last_action/point`；WASM 单独 `nv_view_event_*` 接口，旧接口不变，显式切换时先释放旧视口。没有 JS 帧解析、网络依赖、第二求解器或 MATLAB 全面兼容声明。

### 验证状态

本地已通过默认1,485、扩展1,523项零失败（54项明确忽略）、49项独立验收、三种严格Clippy、10项独立Rust Debug/O3/1MiB直跑、100,003个内存数学采样点三预算压力、32项真实WASM接口；原生CLI二进制与父提交逐字节一致，80+82+11组旧生产输出、诊断、退出码及独立长记录复跑逐字节通过。[真实离线 Chromium 专项CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53047426219)已通过（159.0.8154.112，V16项及R真实资源/文件测试，零外部网络请求、零页面错误）。第一次复验发现同文件选择未触发change的测试流程问题，修复仅明确走真实Load重放，原断言均保留。长文件真实3片读取、73完整组、预算12实际保留11点（普通1/候选5/Event5），采样分配2112字节。首次Windows标准任务通过，完整复验Ubuntu与Windows标准CI也均成功（扩展CI独立）；此为开发源码功能，不是新正式发行版或 MATLAB 性能对比。
